// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/number-builtins-reducer-inl.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::builtins::copies::src::base::strong_alias::StrongAlias_IsKnownTaggedPointerTag_bool;
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_4a7d, AssemblerOpInterface_4a7d_ControlFlowHelper_IfState, Assembler_e670,
};
use crate::src::codegen::turboshaft_builtins_assembler::{BuiltinsReducer_3ab1, FeedbackCollectorReducer_35d3};
use crate::src::common::globals::{BinaryOperationFeedback, branch_hint};
use crate::src::common::operation::operation;
use crate::src::compiler::turboshaft::assembler::{
    ConditionWithHint, LabelBase_0_BigInt, LabelBase_0_Object, LabelBase_0_Word32, Label_BigInt, Label_Object,
    Label_Word32,
};
use crate::src::compiler::turboshaft::index::{ConstOrV_Word32_u32, V_BigInt, V_Context, V_Object, V_Word32};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::runtime_call_descriptors::runtime_BigIntUnaryOp_Arguments;
use crate::src::copies::lib::tuple::{
    get_0_bool_V_BigInt, get_0_bool_V_Object, get_0_bool_V_Word32, get_1_bool_V_BigInt, get_1_bool_V_Object,
    get_1_bool_V_Word32, tuple_V_Object,
};
use crate::src::execution::isolate::Isolate;
use crate::src::interpreter::interpreter_generator_tsa::BytecodeHandlerReducer_57de;
use crate::src::objects::smi::Smi;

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
    pub unsafe fn BitwiseNot(this: *mut Self, context: V_Context, input: V_Object) -> V_Object {
        rt::local!(done, Label_Object);
        Label_Object::ctor_3d6d(done, this, LabelBase_0_Object::kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        rt::local!(if_number, Label_Word32);
        Label_Word32::ctor_db54(if_number, this, LabelBase_0_Word32::kUnknown, SourceLocation::CurrentIfDebug());
        let _if_number = rt::guard(if_number);
        rt::local!(if_bigint, Label_BigInt);
        Label_BigInt::ctor_d9e9(if_bigint, this, LabelBase_0_BigInt::kUnknown, SourceLocation::CurrentIfDebug());
        let _if_bigint = rt::guard(if_bigint);
        BuiltinsReducer_3ab1::TaggedToWord32OrBigIntImpl_1(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base,
            context,
            input,
            StrongAlias_IsKnownTaggedPointerTag_bool::new(false),
            if_number,
            if_bigint,
            std::ptr::null_mut::<Label_BigInt>(),
        );
        // Number case.
        let mut parts = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_Word32(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            if_number,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_31: *mut bool = get_0_bool_V_Word32(&raw mut parts);
        let w32: *mut V_Word32 = get_1_bool_V_Word32(&raw mut parts);
        let temp = AssemblerOpInterface_4a7d::ConvertInt32ToNumber(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            AssemblerOpInterface_4a7d::Word32BitwiseNot(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(*w32),
            ),
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_4a7d_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_4a7d::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindIf(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_4a7d::IsSmi(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                V_Object::new_Number(temp),
                            ),
                            branch_hint::kNone,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    FeedbackCollectorReducer_35d3::CombineFeedback(
                        &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
                        BinaryOperationFeedback::kSignedSmall as i32,
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindElse(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    FeedbackCollectorReducer_35d3::CombineFeedback(
                        &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
                        BinaryOperationFeedback::kNumber as i32,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_4a7d::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Object(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            done,
            &tuple_V_Object::new_V_Number_ref_0(temp),
        );
        // BigInt case.
        let mut parts_2 = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_BigInt(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            if_bigint,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_43: *mut bool = get_0_bool_V_BigInt(&raw mut parts_2);
        let bigint_value: *mut V_BigInt = get_1_bool_V_BigInt(&raw mut parts_2);
        if FeedbackCollectorReducer_35d3::HasFeedbackCollector() {}
        AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Object(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            done,
            &tuple_V_Object::new_V_BigInt_0(BuiltinsReducer_3ab1::CallRuntime_BigIntUnaryOp(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base,
                context,
                &runtime_BigIntUnaryOp_Arguments {
                    x: *bigint_value,
                    opcode: AssemblerOpInterface_4a7d::SmiConstant(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        Smi::FromEnum_Operation(operation::kBitwiseNot),
                    ),
                },
            )),
        );
        let mut parts_3 = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_Object(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_54: *mut bool = get_0_bool_V_Object(&raw mut parts_3);
        let result: *mut V_Object = get_1_bool_V_Object(&raw mut parts_3);
        *result
    }
}
