// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/number-builtins-reducer-inl.h

use std::ptr;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::tuple::{TupleBoolV, TupleV};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::template_meta_programming::list::List1_2;
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::AssemblerBytecodeHandlerReducer;
use crate::src::codegen::turboshaft_builtins_assembler::{BuiltinsReducer, FeedbackCollectorReducer};
use crate::src::common::globals::{BinaryOperationFeedbackType, BranchHint};
use crate::src::common::operation::Operation;
use crate::src::compiler::turboshaft::assembler::{
    Asm, AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer, ConditionWithHint,
    ControlFlowHelperIfStateBytecodeHandlerReducer, Label, LabelBase, LabelBaseLikelyness,
};
use crate::src::compiler::turboshaft::index::{ConstOrV, V, Word32};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::runtime_call_descriptors::BigIntUnaryOpArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::interpreter::interpreter_generator_tsa::BytecodeHandlerReducer;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::Number;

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
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct::<Self, AssemblerBytecodeHandlerReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase<false, Word32>>,
            if_number = Label::<LabelBase<false, Word32>>::construct::<Self, AssemblerBytecodeHandlerReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase<false, BigInt>>,
            if_bigint = Label::<LabelBase<false, BigInt>>::construct::<Self, AssemblerBytecodeHandlerReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        BuiltinsReducer::tagged_to_word32_or_bigint_impl(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            context,
            input,
            StrongAlias::new(false),
            if_number,
            if_bigint,
            ptr::null_mut(),
        );
        // Number case.
        let w32 = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_word32(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            if_number,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        let temp = AssemblerOpInterfaceBytecodeHandlerReducer::convert_int32_to_number::<(), (), (), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceBytecodeHandlerReducer::word32_bitwise_not(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(w32),
            ),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
            if AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConditionWithHint::new(
                    AssemblerOpInterfaceBytecodeHandlerReducer::is_smi(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v(temp),
                    ),
                    BranchHint::None,
                ),
                &raw mut state,
            ) {
                FeedbackCollectorReducer::combine_feedback(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    BinaryOperationFeedbackType::SignedSmall as i32,
                );
                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
            if AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            ) {
                FeedbackCollectorReducer::combine_feedback(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    BinaryOperationFeedbackType::Number as i32,
                );
                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
        }
        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
            _,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            List1_2,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleV::<V<Object>>::from_value_2::<_, Number>(temp),
        );
        // BigInt case.
        let bigint_value =
            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<_, TupleBoolV<V<BigInt>>, List1_2>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                if_bigint,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        if FeedbackCollectorReducer::has_feedback_collector() {
            // Feedback has been set already in `tagged_to_word32_or_bigint_impl`.
        }
        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
            _,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            List1_2,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleV::<V<Object>>::from_value_2::<_, BigInt>(BuiltinsReducer::call_runtime_bigint_unary_op(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                context,
                &BigIntUnaryOpArguments {
                    x: bigint_value,
                    opcode: AssemblerOpInterfaceBytecodeHandlerReducer::smi_constant_machine_lowering_reducer(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Smi::from_enum_operation(Operation::BitwiseNot),
                    ),
                },
            )),
        );
        let result =
            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<_, TupleBoolV<V<Object>>, List1_2>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                done,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        result
    }
}

rt::forward!(NumberBuiltinsReducer as Asm<AssemblerBytecodeHandlerReducer>: asm(this: *mut Self) -> *mut AssemblerBytecodeHandlerReducer = Self::asm);
