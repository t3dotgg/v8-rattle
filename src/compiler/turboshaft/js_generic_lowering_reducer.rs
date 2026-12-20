// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/js-generic-lowering-reducer.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::tuple::__Cr_tuple_39ed7;
use crate::opaque::LazyDeoptOnThrowTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::branch_hint;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, Assembler_GraphVisitor_bef9, ConditionWithHint, GraphEmitter_f57e, ReducerBase, kUnknown,
    turboshaft_Label_6dde7,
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
use crate::src::compiler::turboshaft::dataview_lowering_reducer::DataViewLoweringReducer;
use crate::src::compiler::turboshaft::index::{LazyFrameState, OpIndex, OptionalV, V};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer_d739;
use crate::src::compiler::turboshaft::operations::{
    GenericBinopOp_Kind, GenericUnopOp_Kind, generic_binop_op_kind, generic_unop_op_kind,
    object_is_op_input_assumptions, object_is_op_kind,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::copies::lib::tuple::get_1_bool_V_Object;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::{Object, Object_Conversion, object_conversion};
use crate::src::objects::smi::Smi;
use crate::src::objects::union::{Numeric, internal_Union_e13b5};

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
pub struct JSGenericLoweringReducer_eca8 {
    pub base: DataViewLoweringReducer<MachineLoweringReducer_d739>,
    pub isolate_: *mut Isolate,
}

impl JSGenericLoweringReducer_eca8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DataViewLoweringReducer::<MachineLoweringReducer_d739>::turboshaft_ctor_977d5(
            this as *mut DataViewLoweringReducer<MachineLoweringReducer_d739>,
        );
        (*this).isolate_ = PipelineData::isolate(Assembler_GraphVisitor_bef9::data(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DataViewLoweringReducer::<MachineLoweringReducer_d739>::turboshaft_dtor_2527f(
            this as *mut DataViewLoweringReducer<MachineLoweringReducer_d739>,
        );
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_bef9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_bef9
    }

    #[inline]
    pub unsafe fn ReduceGenericBinop(
        this: *mut Self,
        left: V<Object>,
        right: V<Object>,
        frame_state: V<LazyFrameState>,
        context: V<Context>,
        kind: GenericBinopOp_Kind,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> V<Object> {
        // Note that we're **not** calling the __WithFeedback variants of the
        // generic builtins, on purpose. There have been several experiments with
        // this in the past, and we always concluded that it wasn't worth it. The
        // latest experiment was ended with this commit:
        // https://crrev.com/c/4110858.
        match kind {
            generic_binop_op_kind::kAdd => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_Add(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
                    context,
                    &builtin_Add_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kMultiply => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_Multiply(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
                    context,
                    &builtin_Multiply_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kSubtract => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_Subtract(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
                    context,
                    &builtin_Subtract_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kDivide => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_Divide(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
                    context,
                    &builtin_Divide_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kModulus => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_Modulus(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
                    context,
                    &builtin_Modulus_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kExponentiate => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_Exponentiate(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
                    context,
                    &builtin_Exponentiate_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kBitwiseAnd => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_BitwiseAnd(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
                    context,
                    &builtin_BitwiseAnd_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kBitwiseOr => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_BitwiseOr(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
                    context,
                    &builtin_BitwiseOr_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kBitwiseXor => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_BitwiseXor(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
                    context,
                    &builtin_BitwiseXor_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kShiftLeft => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_ShiftLeft(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
                    context,
                    &builtin_ShiftLeft_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kShiftRight => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_ShiftRight(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
                    context,
                    &builtin_ShiftRight_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kShiftRightLogical => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_ShiftRightLogical(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
                    context,
                    &builtin_ShiftRightLogical_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kEqual => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_Equal(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
                    context,
                    &builtin_Equal_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kStrictEqual => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_StrictEqual(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
                    context,
                    &builtin_StrictEqual_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kLessThan => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_LessThan(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
                    context,
                    &builtin_LessThan_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kLessThanOrEqual => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_LessThanOrEqual(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
                    context,
                    &builtin_LessThanOrEqual_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kGreaterThan => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_GreaterThan(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
                    context,
                    &builtin_GreaterThan_Arguments { left, right },
                    lazy_deopt_on_throw,
                );
            }
            generic_binop_op_kind::kGreaterThanOrEqual => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_GreaterThanOrEqual(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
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
        input: V<Object>,
        frame_state: V<LazyFrameState>,
        context: V<Context>,
        kind: GenericUnopOp_Kind,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> V<Object> {
        match kind {
            generic_unop_op_kind::kBitwiseNot => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_BitwiseNot(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
                    context,
                    &builtin_BitwiseNot_Arguments { input },
                    lazy_deopt_on_throw,
                );
            }
            generic_unop_op_kind::kNegate => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_Negate(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
                    context,
                    &builtin_Negate_Arguments { input },
                    lazy_deopt_on_throw,
                );
            }
            generic_unop_op_kind::kIncrement => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_Increment(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
                    context,
                    &builtin_Increment_Arguments { input },
                    lazy_deopt_on_throw,
                );
            }
            generic_unop_op_kind::kDecrement => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_Decrement(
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
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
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
        input: V<Object>,
        frame_state: V<LazyFrameState>,
        context: V<Context>,
        kind: Object_Conversion,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        rt::local!(done, turboshaft_Label_6dde7<Object>);
        turboshaft_Label_6dde7::<Object>::ctor_1927(done, this, kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        // Avoid builtin call for Smis and HeapNumbers.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_e1747::<Object>(&raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_18f95(&raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, input, object_is_op_kind::kNumber, object_is_op_input_assumptions::kNone), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(input));
        match kind {
            object_conversion::kToNumber => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_aec23::<Object>(&raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<internal_Union_e13b5<Smi, HeapNumber>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_ToNumber(&raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state), context, &builtin_ToNumber_Arguments { input }, lazy_deopt_on_throw)));
            }
            object_conversion::kToNumeric => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_aec23::<Object>(&raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<Numeric>(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::CallBuiltin_ToNumeric(&raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state), context, &builtin_ToNumeric_Arguments { input }, lazy_deopt_on_throw)));
            }
            _ => {}
        }
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Object_Label_Object_ref_SourceLocation_5684_14410(&raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Object(&raw mut parts);
        (*result).base
    }
}
