// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/number-builtins-reducer-inl.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::tuple::__Cr_tuple_39ed7;
use crate::opaque::IsKnownTaggedPointerTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::Assembler_e670;
use crate::src::codegen::turboshaft_builtins_assembler::{BuiltinsReducer_3ab1, FeedbackCollectorReducer_35d3};
use crate::src::common::globals::{BinaryOperationFeedback, branch_hint};
use crate::src::common::operation::operation;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, AssemblerOpInterface_ControlFlowHelper_IfState, ConditionWithHint, GraphEmitter_b11c,
    ReducerBase, kUnknown, turboshaft_Label_6dde7,
};
use crate::src::compiler::turboshaft::index::{ConstOrV_Word32_u32, V, WordWithBits};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::runtime_call_descriptors::runtime_BigIntUnaryOp_Arguments;
use crate::src::copies::lib::tuple::{get_1_bool_V_BigInt, get_1_bool_V_Object, get_1_bool_V_Word32};
use crate::src::execution::isolate::Isolate;
use crate::src::interpreter::interpreter_generator_tsa::BytecodeHandlerReducer_57de;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::internal_Union_e13b5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberBuiltinsReducer_5626 {
    pub base: BytecodeHandlerReducer_57de,
    pub isolate_: *mut Isolate,
}

impl NumberBuiltinsReducer_5626 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeHandlerReducer_57de::ctor(this as *mut BytecodeHandlerReducer_57de);
        (*this).isolate_ = PipelineData::isolate(Assembler_e670::data(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeHandlerReducer_57de::dtor(this as *mut BytecodeHandlerReducer_57de); }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_e670 { (this as *mut u8).sub(32) as *mut Assembler_e670 }

    #[inline]
    pub unsafe fn BitwiseNot(this: *mut Self, context: V<Context>, input: V<Object>) -> V<Object> {
        rt::local!(done, turboshaft_Label_6dde7<Object>);
        turboshaft_Label_6dde7::<Object>::ctor_NumberBuiltinsReducer_5626_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        rt::local!(if_number, turboshaft_Label_6dde7<WordWithBits<32>>);
        turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_NumberBuiltinsReducer_5626_ptr(
            if_number,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _if_number = rt::guard(if_number);
        rt::local!(if_bigint, turboshaft_Label_6dde7<BigInt>);
        turboshaft_Label_6dde7::<BigInt>::ctor_NumberBuiltinsReducer_5626_ptr(
            if_bigint,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _if_bigint = rt::guard(if_bigint);
        BuiltinsReducer_3ab1::TaggedToWord32OrBigIntImpl_1(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base,
            context,
            input,
            StrongAlias::<IsKnownTaggedPointerTag, bool>::base_new_T_68e01(false),
            if_number,
            if_bigint,
            std::ptr::null_mut::<turboshaft_Label_6dde7<BigInt>>(),
        );
        // Number case.
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_954fd(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, if_number, SourceLocation::CurrentIfDebug());
        let w32 = get_1_bool_V_Word32(&raw mut parts);
        let temp =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ConvertInt32ToNumber_V_Word32_c0f71(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::Word32BitwiseNot(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(*w32),
                ),
            );
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_b11c>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_cec25(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_IsSmi_V_Object_824ce(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, V::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(temp)), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    FeedbackCollectorReducer_35d3::CombineFeedback(
                        &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
                        BinaryOperationFeedback::kSignedSmall as i32,
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_796cc(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    FeedbackCollectorReducer_35d3::CombineFeedback(
                        &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
                        BinaryOperationFeedback::kNumber as i32,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_98d1d::<
            Object,
        >(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            done,
            &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<internal_Union_e13b5<Smi, HeapNumber>>(temp),
        );
        // BigInt case.
        let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_BigInt_Label_BigInt_ref_SourceLocation_5684_c2f75(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, if_bigint, SourceLocation::CurrentIfDebug());
        let bigint_value = get_1_bool_V_BigInt(&raw mut parts_2);
        if FeedbackCollectorReducer_35d3::HasFeedbackCollector() {
            // Feedback has been set already in `TaggedToWord32OrBigIntImpl`.
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_98d1d::<Object>(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<BigInt>(BuiltinsReducer_3ab1::CallRuntime_BigIntUnaryOp(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base, context, &runtime_BigIntUnaryOp_Arguments { x: *bigint_value, opcode: AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_SmiConstant_Tagged_Smi_f3045(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, Smi::internal_FromEnum_T_92_1a48d(operation::kBitwiseNot)) })));
        let mut parts_3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Object_Label_Object_ref_SourceLocation_5684_574e9(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Object(&raw mut parts_3);
        *result
    }
}
