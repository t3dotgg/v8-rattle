// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/js-generic-lowering-reducer.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::LazyDeoptOnThrow;
use crate::src::common::globals::branch_hint;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_3260, Assembler_GraphVisitor_bef9, ConditionWithHint, LabelBase_0_Object, Label_Object,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    builtin_Add_Arguments, builtin_BitwiseAnd_Arguments, builtin_BitwiseNot_Arguments, builtin_BitwiseOr_Arguments,
    builtin_BitwiseXor_Arguments, builtin_Decrement_Arguments, builtin_Divide_Arguments, builtin_Equal_Arguments,
    builtin_Exponentiate_Arguments, builtin_GreaterThanOrEqual_Arguments, builtin_GreaterThan_Arguments,
    builtin_Increment_Arguments, builtin_LessThanOrEqual_Arguments, builtin_LessThan_Arguments,
    builtin_Modulus_Arguments, builtin_Multiply_Arguments, builtin_Negate_Arguments, builtin_ShiftLeft_Arguments,
    builtin_ShiftRightLogical_Arguments, builtin_ShiftRight_Arguments, builtin_StrictEqual_Arguments,
    builtin_Subtract_Arguments, builtin_ToNumber_Arguments, builtin_ToNumeric_Arguments,
};
use crate::src::compiler::turboshaft::dataview_lowering_reducer::DataViewLoweringReducer_ed97;
use crate::src::compiler::turboshaft::index::{OpIndex, OptionalV_LazyFrameState, V_Context, V_LazyFrameState, V_Object};
use crate::src::compiler::turboshaft::operations::{
    GenericBinopOp_Kind, GenericUnopOp_Kind, generic_binop_op_kind, generic_unop_op_kind,
    object_is_op_input_assumptions, object_is_op_kind,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::copies::lib::tuple::{get_0_bool_V_Object, get_1_bool_V_Object, tuple_V_Object};
use crate::src::execution::isolate::Isolate;
use crate::src::objects::objects::{Object_Conversion, object_conversion};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGenericLoweringReducer_eca8 {
    pub base: DataViewLoweringReducer_ed97,
    pub isolate_: *mut Isolate,
}

impl JSGenericLoweringReducer_eca8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DataViewLoweringReducer_ed97::ctor(this as *mut DataViewLoweringReducer_ed97);
        (*this).isolate_ = PipelineData::isolate(Assembler_GraphVisitor_bef9::data(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DataViewLoweringReducer_ed97::dtor(this as *mut DataViewLoweringReducer_ed97);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_bef9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_bef9
    }

    #[inline]
    pub unsafe fn ReduceGenericBinop(
        this: *mut Self,
        left: V_Object,
        right: V_Object,
        frame_state: V_LazyFrameState,
        context: V_Context,
        kind: GenericBinopOp_Kind,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V_Object {
        // Note that we're **not** calling the __WithFeedback variants of the
        // generic builtins, on purpose. There have been several experiments with
        // this in the past, and we always concluded that it wasn't worth it. The
        // latest experiment was ended with this commit:
        // https://crrev.com/c/4110858.
        match kind {
            generic_binop_op_kind::kAdd => {
                return AssemblerOpInterface_3260::CallBuiltin_Add(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_Add_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kMultiply => {
                return AssemblerOpInterface_3260::CallBuiltin_Multiply(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_Multiply_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kSubtract => {
                return AssemblerOpInterface_3260::CallBuiltin_Subtract(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_Subtract_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kDivide => {
                return AssemblerOpInterface_3260::CallBuiltin_Divide(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_Divide_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kModulus => {
                return AssemblerOpInterface_3260::CallBuiltin_Modulus(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_Modulus_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kExponentiate => {
                return AssemblerOpInterface_3260::CallBuiltin_Exponentiate(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_Exponentiate_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kBitwiseAnd => {
                return AssemblerOpInterface_3260::CallBuiltin_BitwiseAnd(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_BitwiseAnd_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kBitwiseOr => {
                return AssemblerOpInterface_3260::CallBuiltin_BitwiseOr(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_BitwiseOr_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kBitwiseXor => {
                return AssemblerOpInterface_3260::CallBuiltin_BitwiseXor(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_BitwiseXor_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kShiftLeft => {
                return AssemblerOpInterface_3260::CallBuiltin_ShiftLeft(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_ShiftLeft_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kShiftRight => {
                return AssemblerOpInterface_3260::CallBuiltin_ShiftRight(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_ShiftRight_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kShiftRightLogical => {
                return AssemblerOpInterface_3260::CallBuiltin_ShiftRightLogical(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_ShiftRightLogical_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kEqual => {
                return AssemblerOpInterface_3260::CallBuiltin_Equal(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_Equal_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kStrictEqual => {
                return AssemblerOpInterface_3260::CallBuiltin_StrictEqual(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_StrictEqual_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kLessThan => {
                return AssemblerOpInterface_3260::CallBuiltin_LessThan(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_LessThan_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kLessThanOrEqual => {
                return AssemblerOpInterface_3260::CallBuiltin_LessThanOrEqual(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_LessThanOrEqual_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kGreaterThan => {
                return AssemblerOpInterface_3260::CallBuiltin_GreaterThan(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_GreaterThan_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kGreaterThanOrEqual => {
                return AssemblerOpInterface_3260::CallBuiltin_GreaterThanOrEqual(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_GreaterThanOrEqual_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn ReduceGenericUnop(
        this: *mut Self,
        input: V_Object,
        frame_state: V_LazyFrameState,
        context: V_Context,
        kind: GenericUnopOp_Kind,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V_Object {
        match kind {
            generic_unop_op_kind::kBitwiseNot => {
                return AssemblerOpInterface_3260::CallBuiltin_BitwiseNot(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_BitwiseNot_Arguments { input },
                    lazy_deopt_on_throw,
                );
            }
            generic_unop_op_kind::kNegate => {
                return AssemblerOpInterface_3260::CallBuiltin_Negate(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_Negate_Arguments { input },
                    lazy_deopt_on_throw,
                );
            }
            generic_unop_op_kind::kIncrement => {
                return AssemblerOpInterface_3260::CallBuiltin_Increment(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_Increment_Arguments { input },
                    lazy_deopt_on_throw,
                );
            }
            generic_unop_op_kind::kDecrement => {
                return AssemblerOpInterface_3260::CallBuiltin_Decrement(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &builtin_Decrement_Arguments { input },
                    lazy_deopt_on_throw,
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn ReduceToNumberOrNumeric(
        this: *mut Self,
        input: V_Object,
        frame_state: V_LazyFrameState,
        context: V_Context,
        kind: Object_Conversion,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> OpIndex {
        rt::local!(done, Label_Object);
        Label_Object::ctor_1927(done, this, LabelBase_0_Object::kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label_Object(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_3260::ObjectIs(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    input,
                    object_is_op_kind::kNumber,
                    object_is_op_input_assumptions::kNone,
                ),
                branch_hint::kNone,
            ),
            done,
            &tuple_V_Object::new_V_Object_ref_0(input),
        );
        match kind {
            object_conversion::kToNumber => {
                AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_Object(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    done,
                    &tuple_V_Object::new_V_Number_0(AssemblerOpInterface_3260::CallBuiltin_ToNumber(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                        context,
                        &builtin_ToNumber_Arguments { input },
                        lazy_deopt_on_throw,
                    )),
                );
            }
            object_conversion::kToNumeric => {
                AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_Object(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    done,
                    &tuple_V_Object::new_V_Numeric_0(AssemblerOpInterface_3260::CallBuiltin_ToNumeric(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                        context,
                        &builtin_ToNumeric_Arguments { input },
                        lazy_deopt_on_throw,
                    )),
                );
            }
            _ => {}
        }
        let mut parts = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label_Object(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_87: *mut bool = get_0_bool_V_Object(&raw mut parts);
        let result: *mut V_Object = get_1_bool_V_Object(&raw mut parts);
        (*result).base
    }
}
