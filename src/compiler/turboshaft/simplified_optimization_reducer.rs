// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/simplified-optimization-reducer.h

use crate::src::base::bits::SignedAddOverflow32;
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, check_for_minus_zero_mode};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_531a, AssemblerOpInterface_62f8, AssemblerOpInterface_9451, Assembler_728f,
    Assembler_GraphVisitor_242c, Assembler_ee4f, EmitProjectionReducer_bd50,
};
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Float64_f64, ConstOrV_Word32_u32, OpIndex, V_Any, V_AnyOrNone, V_EagerFrameState, V_JSPrimitive, V_Object,
    V_Smi, V_Untagged, V_Word, V_Word32,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer_fce5;
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{
    ChangeOrDeoptOp_Kind, ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind, ConvertOp_Kind,
    ConvertUntaggedToJSPrimitiveOp, ObjectIsOp_InputAssumptions, ObjectIsOp_Kind,
    TruncateJSPrimitiveToUntaggedOp_InputAssumptions, TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
    WordBinopDeoptOnOverflowOp, WordBinopDeoptOnOverflowOp_Kind, change_or_deopt_op_kind,
    convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind, convert_op_kind,
    convert_untagged_to_js_primitive_op_input_interpretation, convert_untagged_to_js_primitive_op_js_primitive_kind,
    is_smi_decision, object_is_op_kind, truncate_js_primitive_to_untagged_op_input_assumptions,
    truncate_js_primitive_to_untagged_op_untagged_kind, word_binop_deopt_on_overflow_op_kind,
};
use crate::src::compiler::turboshaft::representations::{
    RegisterRepresentation, WordRepresentation, op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_2e55, UniformReducerAdapter_a5ea, UniformReducerAdapter_cdc9,
};
use crate::src::compiler::turboshaft::utils::{
    ShouldSkipOptimizationStep, any_of_JSPrimitiveKind_9026, multi_c3bb, op_eq_JSPrimitiveKind_52d9,
};
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer_fdf2;
use crate::src::handles::handles::Handle_HeapObject;
use crate::src::numbers::conversions::{DoubleToInt32, IsInt32Double};
use crate::src::objects::casting::{
    TryCast_HeapNumber_HeapObject_Tagged, TryCast_Oddball_HeapObject_Tagged, TryCast_OptimizedOut_HeapObject_Tagged,
    TryCast_TheHole_HeapObject_Tagged,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::oddball::Oddball;
use crate::src::objects::tagged::{Tagged_HeapNumber, Tagged_Oddball, Tagged_OptimizedOut, Tagged_TheHole};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOptimizationReducer_a98b {
    pub base: EmitProjectionReducer_bd50,
    pub matcher_: *const OperationMatcher,
}

impl SimplifiedOptimizationReducer_a98b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EmitProjectionReducer_bd50::ctor(this as *mut EmitProjectionReducer_bd50);
        (*this).matcher_ = AssemblerOpInterface_531a::matcher(
            &raw const (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_bd50::dtor(this as *mut EmitProjectionReducer_bd50); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOptimizationReducer_ea87 {
    pub base: MachineOptimizationReducer_fce5,
    pub matcher_: *const OperationMatcher,
}

impl SimplifiedOptimizationReducer_ea87 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineOptimizationReducer_fce5::ctor(this as *mut MachineOptimizationReducer_fce5);
        (*this).matcher_ = AssemblerOpInterface_62f8::matcher(
            &raw const (*Self::Asm(this))
                .base_BlockOriginTrackingReducer_7550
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
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MachineOptimizationReducer_fce5::dtor(this as *mut MachineOptimizationReducer_fce5);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOptimizationReducer_52fc {
    pub base: VariableReducer_fdf2,
    pub matcher_: *const OperationMatcher,
}

impl SimplifiedOptimizationReducer_52fc {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        VariableReducer_fdf2::ctor(this as *mut VariableReducer_fdf2);
        (*this).matcher_ = AssemblerOpInterface_9451::matcher(
            &raw const (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VariableReducer_fdf2::dtor(this as *mut VariableReducer_fdf2); }
}

impl SimplifiedOptimizationReducer_a98b {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_242c {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_242c
    }
}

impl SimplifiedOptimizationReducer_ea87 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_728f { (this as *mut u8).sub(32) as *mut Assembler_728f }
}

impl SimplifiedOptimizationReducer_52fc {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_ee4f { (this as *mut u8).sub(32) as *mut Assembler_ee4f }
}

impl SimplifiedOptimizationReducer_a98b {
    #[inline]
    pub unsafe fn ReduceTruncateJSPrimitiveToUntagged(
        this: *mut Self,
        input: V_JSPrimitive,
        kind: TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
        input_assumptions: TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> V_Untagged {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let convert: *const ConvertUntaggedToJSPrimitiveOp =
                (*(*this).matcher_).TryCast_ConvertUntaggedToJSPrimitiveOp(V_AnyOrNone::new_JSPrimitive(input));
            if !convert.is_null() {
                match (*convert).kind {
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumber
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumberOrUndefined
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber => {
                        if input_assumptions == truncate_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball
                        {
                            // There is an unnecessary convertion to JSPrimitive. We'll bypass
                            // it and simply to an untagged conversion/truncation.
                            match multi_c3bb((*convert).input_rep, kind) {
                                3 => {
                                    return V_Untagged::new_Word32(
                                        AssemblerOpInterface_531a::JSTruncateFloat64ToWord32(
                                            &raw mut (*Self::Asm(this))
                                                .base_GraphVisitor_6ba4
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            ConstOrV_Float64_f64::new_Float64(
                                                ConvertUntaggedToJSPrimitiveOp::input_Float64(convert),
                                            ),
                                        ),
                                    );
                                }
                                _ => {
                                    // TODO(dmercadier): support more cases.
                                }
                            }
                        }
                        if (*convert).input_interpretation
                            == convert_untagged_to_js_primitive_op_input_interpretation::kSigned
                            && op_eq_MaybeRegisterRepresentation(
                                (*convert).input_rep.base,
                                RegisterRepresentation::Word32().base,
                            )
                            && kind == truncate_js_primitive_to_untagged_op_untagged_kind::kInt32
                        {
                            // Signed conversion from Word32 to Number and back to Word32 can be
                            // completely replaced with the original input.
                            return V_Untagged::new_Word32(ConvertUntaggedToJSPrimitiveOp::input_Word32(convert));
                        }
                        // When converting to a single bit, signedness doesn't matter.
                        if op_eq_MaybeRegisterRepresentation(
                            (*convert).input_rep.base,
                            RegisterRepresentation::Word32().base,
                        ) && kind == truncate_js_primitive_to_untagged_op_untagged_kind::kBit
                        {
                            return V_Untagged::new_Word32(AssemblerOpInterface_531a::Word32Select(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_6ba4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::Word32Equal(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_6ba4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ConstOrV_Word32_u32::new_Word32(ConvertUntaggedToJSPrimitiveOp::input_Word32(
                                        convert,
                                    )),
                                    ConstOrV_Word32_u32::new(0),
                                )),
                                ConstOrV_Word32_u32::new(0),
                                ConstOrV_Word32_u32::new(1),
                            ));
                        }
                    }
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi => {
                        if op_eq_MaybeRegisterRepresentation(
                            (*convert).input_rep.base,
                            RegisterRepresentation::Word32().base,
                        ) && kind == truncate_js_primitive_to_untagged_op_untagged_kind::kInt32
                        {
                            return V_Untagged::new_Word32(ConvertUntaggedToJSPrimitiveOp::input_Word32(convert));
                        }
                    }
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kBigInt
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kBoolean
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kString => {}
                    _ => {}
                }
            }
            let mut cst = Handle_HeapObject::new();
            if kind == truncate_js_primitive_to_untagged_op_untagged_kind::kInt32
                && (*(*this).matcher_).MatchHeapConstant(V_Any::new_JSPrimitive(input), &raw mut cst)
            {
                let mut optimized_out = Tagged_OptimizedOut::new();
                if TryCast_OptimizedOut_HeapObject_Tagged(cst.op_deref(), &raw mut optimized_out) {
                    // OptimizedOut happens in dead code, so this truncation doesn't matter.
                    return V_Untagged::new_Word32(AssemblerOpInterface_531a::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                        0,
                    ));
                } else {
                    let mut hole = Tagged_TheHole::new();
                    if TryCast_TheHole_HeapObject_Tagged(cst.op_deref(), &raw mut hole) {
                        // Holes are allowed for InputAssumptions::kNumberOrOddballOrHole.
                        // Hole->Undefined->NaN->0.
                        return V_Untagged::new_Word32(AssemblerOpInterface_531a::Word32Constant(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            0,
                        ));
                    } else {
                        let mut heap_number = Tagged_HeapNumber::new();
                        if TryCast_HeapNumber_HeapObject_Tagged(cst.op_deref(), &raw mut heap_number) {
                            return V_Untagged::new_Word32(AssemblerOpInterface_531a::Word32Constant(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_6ba4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                DoubleToInt32(HeapNumber::value(heap_number.op_arrow())),
                            ));
                        } else {
                            let mut oddball = Tagged_Oddball::new();
                            if TryCast_Oddball_HeapObject_Tagged(cst.op_deref(), &raw mut oddball) {
                                return V_Untagged::new_Word32(AssemblerOpInterface_531a::Word32Constant(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_6ba4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    DoubleToInt32(Oddball::to_number_raw(oddball.op_arrow())),
                                ));
                            }
                        }
                    }
                }
            }
        }
        V_Untagged::new_OpIndex(UniformReducerAdapter_a5ea::ReduceTruncateJSPrimitiveToUntagged_V_JSPrimitive_5177(
            this as *mut UniformReducerAdapter_a5ea,
            input,
            kind,
            input_assumptions,
        ))
    }
}

impl SimplifiedOptimizationReducer_ea87 {
    #[inline]
    pub unsafe fn ReduceTruncateJSPrimitiveToUntagged(
        this: *mut Self,
        input: V_JSPrimitive,
        kind: TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
        input_assumptions: TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> V_Untagged {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let convert: *const ConvertUntaggedToJSPrimitiveOp =
                (*(*this).matcher_).TryCast_ConvertUntaggedToJSPrimitiveOp(V_AnyOrNone::new_JSPrimitive(input));
            if !convert.is_null() {
                match (*convert).kind {
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumber
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumberOrUndefined
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber => {
                        if input_assumptions == truncate_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball
                        {
                            // There is an unnecessary convertion to JSPrimitive. We'll bypass
                            // it and simply to an untagged conversion/truncation.
                            match multi_c3bb((*convert).input_rep, kind) {
                                3 => {
                                    return V_Untagged::new_Word32(
                                        AssemblerOpInterface_62f8::JSTruncateFloat64ToWord32(
                                            &raw mut (*Self::Asm(this))
                                                .base_BlockOriginTrackingReducer_7550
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
                                            ConstOrV_Float64_f64::new_Float64(
                                                ConvertUntaggedToJSPrimitiveOp::input_Float64(convert),
                                            ),
                                        ),
                                    );
                                }
                                _ => {
                                    // TODO(dmercadier): support more cases.
                                }
                            }
                        }
                        if (*convert).input_interpretation
                            == convert_untagged_to_js_primitive_op_input_interpretation::kSigned
                            && op_eq_MaybeRegisterRepresentation(
                                (*convert).input_rep.base,
                                RegisterRepresentation::Word32().base,
                            )
                            && kind == truncate_js_primitive_to_untagged_op_untagged_kind::kInt32
                        {
                            // Signed conversion from Word32 to Number and back to Word32 can be
                            // completely replaced with the original input.
                            return V_Untagged::new_Word32(ConvertUntaggedToJSPrimitiveOp::input_Word32(convert));
                        }
                        // When converting to a single bit, signedness doesn't matter.
                        if op_eq_MaybeRegisterRepresentation(
                            (*convert).input_rep.base,
                            RegisterRepresentation::Word32().base,
                        ) && kind == truncate_js_primitive_to_untagged_op_untagged_kind::kBit
                        {
                            return V_Untagged::new_Word32(AssemblerOpInterface_62f8::Word32Select(
                                &raw mut (*Self::Asm(this))
                                    .base_BlockOriginTrackingReducer_7550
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
                                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_62f8::Word32Equal(
                                    &raw mut (*Self::Asm(this))
                                        .base_BlockOriginTrackingReducer_7550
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
                                    ConstOrV_Word32_u32::new_Word32(ConvertUntaggedToJSPrimitiveOp::input_Word32(
                                        convert,
                                    )),
                                    ConstOrV_Word32_u32::new(0),
                                )),
                                ConstOrV_Word32_u32::new(0),
                                ConstOrV_Word32_u32::new(1),
                            ));
                        }
                    }
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi => {
                        if op_eq_MaybeRegisterRepresentation(
                            (*convert).input_rep.base,
                            RegisterRepresentation::Word32().base,
                        ) && kind == truncate_js_primitive_to_untagged_op_untagged_kind::kInt32
                        {
                            return V_Untagged::new_Word32(ConvertUntaggedToJSPrimitiveOp::input_Word32(convert));
                        }
                    }
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kBigInt
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kBoolean
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kString => {}
                    _ => {}
                }
            }
            let mut cst = Handle_HeapObject::new();
            if kind == truncate_js_primitive_to_untagged_op_untagged_kind::kInt32
                && (*(*this).matcher_).MatchHeapConstant(V_Any::new_JSPrimitive(input), &raw mut cst)
            {
                let mut optimized_out = Tagged_OptimizedOut::new();
                if TryCast_OptimizedOut_HeapObject_Tagged(cst.op_deref(), &raw mut optimized_out) {
                    // OptimizedOut happens in dead code, so this truncation doesn't matter.
                    return V_Untagged::new_Word32(AssemblerOpInterface_62f8::Word32Constant(
                        &raw mut (*Self::Asm(this))
                            .base_BlockOriginTrackingReducer_7550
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
                        0,
                    ));
                } else {
                    let mut hole = Tagged_TheHole::new();
                    if TryCast_TheHole_HeapObject_Tagged(cst.op_deref(), &raw mut hole) {
                        // Holes are allowed for InputAssumptions::kNumberOrOddballOrHole.
                        // Hole->Undefined->NaN->0.
                        return V_Untagged::new_Word32(AssemblerOpInterface_62f8::Word32Constant(
                            &raw mut (*Self::Asm(this))
                                .base_BlockOriginTrackingReducer_7550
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
                            0,
                        ));
                    } else {
                        let mut heap_number = Tagged_HeapNumber::new();
                        if TryCast_HeapNumber_HeapObject_Tagged(cst.op_deref(), &raw mut heap_number) {
                            return V_Untagged::new_Word32(AssemblerOpInterface_62f8::Word32Constant(
                                &raw mut (*Self::Asm(this))
                                    .base_BlockOriginTrackingReducer_7550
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
                                DoubleToInt32(HeapNumber::value(heap_number.op_arrow())),
                            ));
                        } else {
                            let mut oddball = Tagged_Oddball::new();
                            if TryCast_Oddball_HeapObject_Tagged(cst.op_deref(), &raw mut oddball) {
                                return V_Untagged::new_Word32(AssemblerOpInterface_62f8::Word32Constant(
                                    &raw mut (*Self::Asm(this))
                                        .base_BlockOriginTrackingReducer_7550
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
                                    DoubleToInt32(Oddball::to_number_raw(oddball.op_arrow())),
                                ));
                            }
                        }
                    }
                }
            }
        }
        V_Untagged::new_OpIndex(UniformReducerAdapter_cdc9::ReduceTruncateJSPrimitiveToUntagged_V_JSPrimitive_d167(
            this as *mut UniformReducerAdapter_cdc9,
            input,
            kind,
            input_assumptions,
        ))
    }
}

impl SimplifiedOptimizationReducer_52fc {
    #[inline]
    pub unsafe fn ReduceTruncateJSPrimitiveToUntagged(
        this: *mut Self,
        input: V_JSPrimitive,
        kind: TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
        input_assumptions: TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> V_Untagged {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let convert: *const ConvertUntaggedToJSPrimitiveOp =
                (*(*this).matcher_).TryCast_ConvertUntaggedToJSPrimitiveOp(V_AnyOrNone::new_JSPrimitive(input));
            if !convert.is_null() {
                match (*convert).kind {
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumber
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumberOrUndefined
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber => {
                        if input_assumptions == truncate_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball
                        {
                            // There is an unnecessary convertion to JSPrimitive. We'll bypass
                            // it and simply to an untagged conversion/truncation.
                            match multi_c3bb((*convert).input_rep, kind) {
                                3 => {
                                    return V_Untagged::new_Word32(
                                        AssemblerOpInterface_9451::JSTruncateFloat64ToWord32(
                                            &raw mut (*Self::Asm(this))
                                                .base_ExplicitTruncationReducer_14fc
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            ConstOrV_Float64_f64::new_Float64(
                                                ConvertUntaggedToJSPrimitiveOp::input_Float64(convert),
                                            ),
                                        ),
                                    );
                                }
                                _ => {
                                    // TODO(dmercadier): support more cases.
                                }
                            }
                        }
                        if (*convert).input_interpretation
                            == convert_untagged_to_js_primitive_op_input_interpretation::kSigned
                            && op_eq_MaybeRegisterRepresentation(
                                (*convert).input_rep.base,
                                RegisterRepresentation::Word32().base,
                            )
                            && kind == truncate_js_primitive_to_untagged_op_untagged_kind::kInt32
                        {
                            // Signed conversion from Word32 to Number and back to Word32 can be
                            // completely replaced with the original input.
                            return V_Untagged::new_Word32(ConvertUntaggedToJSPrimitiveOp::input_Word32(convert));
                        }
                        // When converting to a single bit, signedness doesn't matter.
                        if op_eq_MaybeRegisterRepresentation(
                            (*convert).input_rep.base,
                            RegisterRepresentation::Word32().base,
                        ) && kind == truncate_js_primitive_to_untagged_op_untagged_kind::kBit
                        {
                            return V_Untagged::new_Word32(AssemblerOpInterface_9451::Word32Select(
                                &raw mut (*Self::Asm(this))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_9451::Word32Equal(
                                    &raw mut (*Self::Asm(this))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ConstOrV_Word32_u32::new_Word32(ConvertUntaggedToJSPrimitiveOp::input_Word32(
                                        convert,
                                    )),
                                    ConstOrV_Word32_u32::new(0),
                                )),
                                ConstOrV_Word32_u32::new(0),
                                ConstOrV_Word32_u32::new(1),
                            ));
                        }
                    }
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi => {
                        if op_eq_MaybeRegisterRepresentation(
                            (*convert).input_rep.base,
                            RegisterRepresentation::Word32().base,
                        ) && kind == truncate_js_primitive_to_untagged_op_untagged_kind::kInt32
                        {
                            return V_Untagged::new_Word32(ConvertUntaggedToJSPrimitiveOp::input_Word32(convert));
                        }
                    }
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kBigInt
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kBoolean
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kString => {}
                    _ => {}
                }
            }
            let mut cst = Handle_HeapObject::new();
            if kind == truncate_js_primitive_to_untagged_op_untagged_kind::kInt32
                && (*(*this).matcher_).MatchHeapConstant(V_Any::new_JSPrimitive(input), &raw mut cst)
            {
                let mut optimized_out = Tagged_OptimizedOut::new();
                if TryCast_OptimizedOut_HeapObject_Tagged(cst.op_deref(), &raw mut optimized_out) {
                    // OptimizedOut happens in dead code, so this truncation doesn't matter.
                    return V_Untagged::new_Word32(AssemblerOpInterface_9451::Word32Constant(
                        &raw mut (*Self::Asm(this))
                            .base_ExplicitTruncationReducer_14fc
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        0,
                    ));
                } else {
                    let mut hole = Tagged_TheHole::new();
                    if TryCast_TheHole_HeapObject_Tagged(cst.op_deref(), &raw mut hole) {
                        // Holes are allowed for InputAssumptions::kNumberOrOddballOrHole.
                        // Hole->Undefined->NaN->0.
                        return V_Untagged::new_Word32(AssemblerOpInterface_9451::Word32Constant(
                            &raw mut (*Self::Asm(this))
                                .base_ExplicitTruncationReducer_14fc
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            0,
                        ));
                    } else {
                        let mut heap_number = Tagged_HeapNumber::new();
                        if TryCast_HeapNumber_HeapObject_Tagged(cst.op_deref(), &raw mut heap_number) {
                            return V_Untagged::new_Word32(AssemblerOpInterface_9451::Word32Constant(
                                &raw mut (*Self::Asm(this))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                DoubleToInt32(HeapNumber::value(heap_number.op_arrow())),
                            ));
                        } else {
                            let mut oddball = Tagged_Oddball::new();
                            if TryCast_Oddball_HeapObject_Tagged(cst.op_deref(), &raw mut oddball) {
                                return V_Untagged::new_Word32(AssemblerOpInterface_9451::Word32Constant(
                                    &raw mut (*Self::Asm(this))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    DoubleToInt32(Oddball::to_number_raw(oddball.op_arrow())),
                                ));
                            }
                        }
                    }
                }
            }
        }
        V_Untagged::new_OpIndex(UniformReducerAdapter_2e55::ReduceTruncateJSPrimitiveToUntagged_V_JSPrimitive_41da(
            this as *mut UniformReducerAdapter_2e55,
            input,
            kind,
            input_assumptions,
        ))
    }
}

impl SimplifiedOptimizationReducer_a98b {
    #[inline]
    pub unsafe fn ReduceTruncateJSPrimitiveToWord32OrDeopt(
        this: *mut Self,
        input: V_JSPrimitive,
        frame_state: V_EagerFrameState,
        input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        feedback: *const FeedbackSource,
    ) -> V_Word32 {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            // Fold TruncateJSPrimitiveToWord32OrDeopt(ConvertUntaggedToJSPrimitive(x))
            // -> x if the conversion kinds are compatible.
            let convert: *const ConvertUntaggedToJSPrimitiveOp =
                (*(*this).matcher_).TryCast_ConvertUntaggedToJSPrimitiveOp(V_AnyOrNone::new_JSPrimitive(input));
            if !convert.is_null() {
                let is_valid_conversion: bool =
                    if input_requirement == convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kSmi {
                        (*convert).kind == convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi
                    } else {
                        op_eq_JSPrimitiveKind_52d9(
                            (*convert).kind,
                            any_of_JSPrimitiveKind_9026::new(
                                &convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi,
                                &convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber,
                                &convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumber,
                            ),
                        )
                    };
                if is_valid_conversion
                    && op_eq_MaybeRegisterRepresentation(
                        (*convert).input_rep.base,
                        RegisterRepresentation::Word32().base,
                    )
                {
                    return ConvertUntaggedToJSPrimitiveOp::input_Word32(convert);
                }
            }
        }
        V_Word32::new_OpIndex(UniformReducerAdapter_a5ea::ReduceTruncateJSPrimitiveToWord32OrDeopt_V_JSPrimitive_bcd9(
            this as *mut UniformReducerAdapter_a5ea,
            input,
            frame_state,
            input_requirement,
            *feedback,
        ))
    }
}

impl SimplifiedOptimizationReducer_ea87 {
    #[inline]
    pub unsafe fn ReduceTruncateJSPrimitiveToWord32OrDeopt(
        this: *mut Self,
        input: V_JSPrimitive,
        frame_state: V_EagerFrameState,
        input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        feedback: *const FeedbackSource,
    ) -> V_Word32 {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            // Fold TruncateJSPrimitiveToWord32OrDeopt(ConvertUntaggedToJSPrimitive(x))
            // -> x if the conversion kinds are compatible.
            let convert: *const ConvertUntaggedToJSPrimitiveOp =
                (*(*this).matcher_).TryCast_ConvertUntaggedToJSPrimitiveOp(V_AnyOrNone::new_JSPrimitive(input));
            if !convert.is_null() {
                let is_valid_conversion: bool =
                    if input_requirement == convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kSmi {
                        (*convert).kind == convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi
                    } else {
                        op_eq_JSPrimitiveKind_52d9(
                            (*convert).kind,
                            any_of_JSPrimitiveKind_9026::new(
                                &convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi,
                                &convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber,
                                &convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumber,
                            ),
                        )
                    };
                if is_valid_conversion
                    && op_eq_MaybeRegisterRepresentation(
                        (*convert).input_rep.base,
                        RegisterRepresentation::Word32().base,
                    )
                {
                    return ConvertUntaggedToJSPrimitiveOp::input_Word32(convert);
                }
            }
        }
        V_Word32::new_OpIndex(UniformReducerAdapter_cdc9::ReduceTruncateJSPrimitiveToWord32OrDeopt_V_JSPrimitive_9ead(
            this as *mut UniformReducerAdapter_cdc9,
            input,
            frame_state,
            input_requirement,
            *feedback,
        ))
    }
}

impl SimplifiedOptimizationReducer_52fc {
    #[inline]
    pub unsafe fn ReduceTruncateJSPrimitiveToWord32OrDeopt(
        this: *mut Self,
        input: V_JSPrimitive,
        frame_state: V_EagerFrameState,
        input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        feedback: *const FeedbackSource,
    ) -> V_Word32 {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            // Fold TruncateJSPrimitiveToWord32OrDeopt(ConvertUntaggedToJSPrimitive(x))
            // -> x if the conversion kinds are compatible.
            let convert: *const ConvertUntaggedToJSPrimitiveOp =
                (*(*this).matcher_).TryCast_ConvertUntaggedToJSPrimitiveOp(V_AnyOrNone::new_JSPrimitive(input));
            if !convert.is_null() {
                let is_valid_conversion: bool =
                    if input_requirement == convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kSmi {
                        (*convert).kind == convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi
                    } else {
                        op_eq_JSPrimitiveKind_52d9(
                            (*convert).kind,
                            any_of_JSPrimitiveKind_9026::new(
                                &convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi,
                                &convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber,
                                &convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumber,
                            ),
                        )
                    };
                if is_valid_conversion
                    && op_eq_MaybeRegisterRepresentation(
                        (*convert).input_rep.base,
                        RegisterRepresentation::Word32().base,
                    )
                {
                    return ConvertUntaggedToJSPrimitiveOp::input_Word32(convert);
                }
            }
        }
        V_Word32::new_OpIndex(UniformReducerAdapter_2e55::ReduceTruncateJSPrimitiveToWord32OrDeopt_V_JSPrimitive_2e0b(
            this as *mut UniformReducerAdapter_2e55,
            input,
            frame_state,
            input_requirement,
            *feedback,
        ))
    }
}

impl SimplifiedOptimizationReducer_a98b {
    #[inline]
    pub unsafe fn ReduceChangeOrDeopt(
        this: *mut Self,
        input: V_Untagged,
        frame_state: V_EagerFrameState,
        kind: ChangeOrDeoptOp_Kind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: *const FeedbackSource,
    ) -> V_Untagged {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if kind == change_or_deopt_op_kind::kFloat64ToInt32 {
                let mut cst = 0.0f64;
                if (*(*this).matcher_).MatchFloat64Constant(V_Any::new_Untagged(input), &raw mut cst)
                    && IsInt32Double(cst)
                {
                    return V_Untagged::new_Word32(AssemblerOpInterface_531a::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                        rt::f64_to_i32(cst),
                    ));
                }
            }
        }
        V_Untagged::new_OpIndex(UniformReducerAdapter_a5ea::ReduceChangeOrDeopt_V_Untagged_71db(
            this as *mut UniformReducerAdapter_a5ea,
            input,
            frame_state,
            kind,
            minus_zero_mode,
            *feedback,
        ))
    }
}

impl SimplifiedOptimizationReducer_ea87 {
    #[inline]
    pub unsafe fn ReduceChangeOrDeopt(
        this: *mut Self,
        input: V_Untagged,
        frame_state: V_EagerFrameState,
        kind: ChangeOrDeoptOp_Kind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: *const FeedbackSource,
    ) -> V_Untagged {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if kind == change_or_deopt_op_kind::kFloat64ToInt32 {
                let mut cst = 0.0f64;
                if (*(*this).matcher_).MatchFloat64Constant(V_Any::new_Untagged(input), &raw mut cst)
                    && IsInt32Double(cst)
                {
                    return V_Untagged::new_Word32(AssemblerOpInterface_62f8::Word32Constant(
                        &raw mut (*Self::Asm(this))
                            .base_BlockOriginTrackingReducer_7550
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
                        rt::f64_to_i32(cst),
                    ));
                }
            }
        }
        V_Untagged::new_OpIndex(UniformReducerAdapter_cdc9::ReduceChangeOrDeopt_V_Untagged_451f(
            this as *mut UniformReducerAdapter_cdc9,
            input,
            frame_state,
            kind,
            minus_zero_mode,
            *feedback,
        ))
    }
}

impl SimplifiedOptimizationReducer_52fc {
    #[inline]
    pub unsafe fn ReduceChangeOrDeopt(
        this: *mut Self,
        input: V_Untagged,
        frame_state: V_EagerFrameState,
        kind: ChangeOrDeoptOp_Kind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: *const FeedbackSource,
    ) -> V_Untagged {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if kind == change_or_deopt_op_kind::kFloat64ToInt32 {
                let mut cst = 0.0f64;
                if (*(*this).matcher_).MatchFloat64Constant(V_Any::new_Untagged(input), &raw mut cst)
                    && IsInt32Double(cst)
                {
                    return V_Untagged::new_Word32(AssemblerOpInterface_9451::Word32Constant(
                        &raw mut (*Self::Asm(this))
                            .base_ExplicitTruncationReducer_14fc
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        rt::f64_to_i32(cst),
                    ));
                }
            }
        }
        V_Untagged::new_OpIndex(UniformReducerAdapter_2e55::ReduceChangeOrDeopt_V_Untagged_ebf3(
            this as *mut UniformReducerAdapter_2e55,
            input,
            frame_state,
            kind,
            minus_zero_mode,
            *feedback,
        ))
    }
}

impl SimplifiedOptimizationReducer_a98b {
    #[inline]
    pub unsafe fn ReduceConvert(
        this: *mut Self,
        input: V_Object,
        from: ConvertOp_Kind,
        to: ConvertOp_Kind,
    ) -> V_Object {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if to == convert_op_kind::kHeapObject {
                match Assembler_GraphVisitor_242c::DecideObjectIsSmi(Self::Asm(this), input) {
                    is_smi_decision::kFalse => return input,
                    is_smi_decision::kTrue => {
                        return V_Object::new_HeapNumber(AssemblerOpInterface_531a::ConvertInt32ToHeapNumber(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            AssemblerOpInterface_531a::UntagSmi(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_6ba4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                V_Smi::Cast_Object(input),
                            ),
                        ));
                    }
                    is_smi_decision::kUnknown => {}
                    _ => {}
                }
            }
            if to == convert_op_kind::kSmi
                && Assembler_GraphVisitor_242c::DecideObjectIsSmi(Self::Asm(this), input) == is_smi_decision::kTrue
            {
                return input;
            }
        }
        V_Object::new_OpIndex(UniformReducerAdapter_a5ea::ReduceConvert_V_Object_Kind_Kind(
            this as *mut UniformReducerAdapter_a5ea,
            input,
            from,
            to,
        ))
    }
}

impl SimplifiedOptimizationReducer_52fc {
    #[inline]
    pub unsafe fn ReduceConvert(
        this: *mut Self,
        input: V_Object,
        from: ConvertOp_Kind,
        to: ConvertOp_Kind,
    ) -> V_Object {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if to == convert_op_kind::kHeapObject {
                match Assembler_ee4f::DecideObjectIsSmi(Self::Asm(this), input) {
                    is_smi_decision::kFalse => return input,
                    is_smi_decision::kTrue => {
                        return V_Object::new_HeapNumber(AssemblerOpInterface_9451::ConvertInt32ToHeapNumber(
                            &raw mut (*Self::Asm(this))
                                .base_ExplicitTruncationReducer_14fc
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            AssemblerOpInterface_9451::UntagSmi(
                                &raw mut (*Self::Asm(this))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                V_Smi::Cast_Object(input),
                            ),
                        ));
                    }
                    is_smi_decision::kUnknown => {}
                    _ => {}
                }
            }
            if to == convert_op_kind::kSmi
                && Assembler_ee4f::DecideObjectIsSmi(Self::Asm(this), input) == is_smi_decision::kTrue
            {
                return input;
            }
        }
        V_Object::new_OpIndex(UniformReducerAdapter_2e55::ReduceConvert_V_Object_Kind_Kind(
            this as *mut UniformReducerAdapter_2e55,
            input,
            from,
            to,
        ))
    }
}

impl SimplifiedOptimizationReducer_a98b {
    #[inline]
    pub unsafe fn ReduceObjectIs(
        this: *mut Self,
        input: V_Object,
        kind: ObjectIsOp_Kind,
        input_assumptions: ObjectIsOp_InputAssumptions,
    ) -> OpIndex {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            match kind {
                object_is_op_kind::kSmi
                | object_is_op_kind::kArrayBufferView
                | object_is_op_kind::kBigInt
                | object_is_op_kind::kBigInt64
                | object_is_op_kind::kCallable
                | object_is_op_kind::kConstructor
                | object_is_op_kind::kDetectableCallable
                | object_is_op_kind::kInternalizedString
                | object_is_op_kind::kReceiver
                | object_is_op_kind::kReceiverOrNullOrUndefined
                | object_is_op_kind::kString
                | object_is_op_kind::kStringOrStringWrapper
                | object_is_op_kind::kStringOrOddball
                | object_is_op_kind::kSymbol
                | object_is_op_kind::kUndetectable
                | object_is_op_kind::kNonCallable
                | object_is_op_kind::kNumber
                | object_is_op_kind::kNumberOrUndefined
                | object_is_op_kind::kNumberFitsInt32
                | object_is_op_kind::kNumberOrBigInt => {
                    if kind == object_is_op_kind::kSmi {
                        match Assembler_GraphVisitor_242c::DecideObjectIsSmi(Self::Asm(this), input) {
                            is_smi_decision::kTrue => {
                                return AssemblerOpInterface_531a::Word32Constant(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_6ba4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    1,
                                )
                                .base;
                            }
                            is_smi_decision::kFalse => {
                                return AssemblerOpInterface_531a::Word32Constant(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_6ba4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    0,
                                )
                                .base;
                            }
                            is_smi_decision::kUnknown => break 'no_change,
                            _ => {}
                        }
                    }
                    if matches!(
                        kind,
                        object_is_op_kind::kSmi
                            | object_is_op_kind::kArrayBufferView
                            | object_is_op_kind::kBigInt
                            | object_is_op_kind::kBigInt64
                            | object_is_op_kind::kCallable
                            | object_is_op_kind::kConstructor
                            | object_is_op_kind::kDetectableCallable
                            | object_is_op_kind::kInternalizedString
                            | object_is_op_kind::kReceiver
                            | object_is_op_kind::kReceiverOrNullOrUndefined
                            | object_is_op_kind::kString
                            | object_is_op_kind::kStringOrStringWrapper
                            | object_is_op_kind::kStringOrOddball
                            | object_is_op_kind::kSymbol
                            | object_is_op_kind::kUndetectable
                            | object_is_op_kind::kNonCallable
                    ) {
                        match Assembler_GraphVisitor_242c::DecideObjectIsSmi(Self::Asm(this), input) {
                            is_smi_decision::kTrue => {
                                return AssemblerOpInterface_531a::Word32Constant(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_6ba4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    0,
                                )
                                .base;
                            }
                            is_smi_decision::kFalse | is_smi_decision::kUnknown => break 'no_change,
                            _ => {}
                        }
                    }
                    match Assembler_GraphVisitor_242c::DecideObjectIsSmi(Self::Asm(this), input) {
                        is_smi_decision::kTrue => {
                            return AssemblerOpInterface_531a::Word32Constant(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_6ba4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                1,
                            )
                            .base;
                        }
                        is_smi_decision::kFalse | is_smi_decision::kUnknown => break 'no_change,
                        _ => {}
                    }
                }
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        UniformReducerAdapter_a5ea::ReduceObjectIs_V_Object_Kind_InputAssumptions(
            this as *mut UniformReducerAdapter_a5ea,
            input,
            kind,
            input_assumptions,
        )
    }
}

impl SimplifiedOptimizationReducer_ea87 {
    #[inline]
    pub unsafe fn ReduceObjectIs(
        this: *mut Self,
        input: V_Object,
        kind: ObjectIsOp_Kind,
        input_assumptions: ObjectIsOp_InputAssumptions,
    ) -> OpIndex {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            match kind {
                object_is_op_kind::kSmi
                | object_is_op_kind::kArrayBufferView
                | object_is_op_kind::kBigInt
                | object_is_op_kind::kBigInt64
                | object_is_op_kind::kCallable
                | object_is_op_kind::kConstructor
                | object_is_op_kind::kDetectableCallable
                | object_is_op_kind::kInternalizedString
                | object_is_op_kind::kReceiver
                | object_is_op_kind::kReceiverOrNullOrUndefined
                | object_is_op_kind::kString
                | object_is_op_kind::kStringOrStringWrapper
                | object_is_op_kind::kStringOrOddball
                | object_is_op_kind::kSymbol
                | object_is_op_kind::kUndetectable
                | object_is_op_kind::kNonCallable
                | object_is_op_kind::kNumber
                | object_is_op_kind::kNumberOrUndefined
                | object_is_op_kind::kNumberFitsInt32
                | object_is_op_kind::kNumberOrBigInt => {
                    if kind == object_is_op_kind::kSmi {
                        match Assembler_728f::DecideObjectIsSmi(Self::Asm(this), input) {
                            is_smi_decision::kTrue => {
                                return AssemblerOpInterface_62f8::Word32Constant(
                                    &raw mut (*Self::Asm(this))
                                        .base_BlockOriginTrackingReducer_7550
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
                                    1,
                                )
                                .base;
                            }
                            is_smi_decision::kFalse => {
                                return AssemblerOpInterface_62f8::Word32Constant(
                                    &raw mut (*Self::Asm(this))
                                        .base_BlockOriginTrackingReducer_7550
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
                                    0,
                                )
                                .base;
                            }
                            is_smi_decision::kUnknown => break 'no_change,
                            _ => {}
                        }
                    }
                    if matches!(
                        kind,
                        object_is_op_kind::kSmi
                            | object_is_op_kind::kArrayBufferView
                            | object_is_op_kind::kBigInt
                            | object_is_op_kind::kBigInt64
                            | object_is_op_kind::kCallable
                            | object_is_op_kind::kConstructor
                            | object_is_op_kind::kDetectableCallable
                            | object_is_op_kind::kInternalizedString
                            | object_is_op_kind::kReceiver
                            | object_is_op_kind::kReceiverOrNullOrUndefined
                            | object_is_op_kind::kString
                            | object_is_op_kind::kStringOrStringWrapper
                            | object_is_op_kind::kStringOrOddball
                            | object_is_op_kind::kSymbol
                            | object_is_op_kind::kUndetectable
                            | object_is_op_kind::kNonCallable
                    ) {
                        match Assembler_728f::DecideObjectIsSmi(Self::Asm(this), input) {
                            is_smi_decision::kTrue => {
                                return AssemblerOpInterface_62f8::Word32Constant(
                                    &raw mut (*Self::Asm(this))
                                        .base_BlockOriginTrackingReducer_7550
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
                                    0,
                                )
                                .base;
                            }
                            is_smi_decision::kFalse | is_smi_decision::kUnknown => break 'no_change,
                            _ => {}
                        }
                    }
                    match Assembler_728f::DecideObjectIsSmi(Self::Asm(this), input) {
                        is_smi_decision::kTrue => {
                            return AssemblerOpInterface_62f8::Word32Constant(
                                &raw mut (*Self::Asm(this))
                                    .base_BlockOriginTrackingReducer_7550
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
                                1,
                            )
                            .base;
                        }
                        is_smi_decision::kFalse | is_smi_decision::kUnknown => break 'no_change,
                        _ => {}
                    }
                }
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        UniformReducerAdapter_cdc9::ReduceObjectIs_V_Object_Kind_InputAssumptions(
            this as *mut UniformReducerAdapter_cdc9,
            input,
            kind,
            input_assumptions,
        )
    }
}

impl SimplifiedOptimizationReducer_52fc {
    #[inline]
    pub unsafe fn ReduceObjectIs(
        this: *mut Self,
        input: V_Object,
        kind: ObjectIsOp_Kind,
        input_assumptions: ObjectIsOp_InputAssumptions,
    ) -> OpIndex {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            match kind {
                object_is_op_kind::kSmi
                | object_is_op_kind::kArrayBufferView
                | object_is_op_kind::kBigInt
                | object_is_op_kind::kBigInt64
                | object_is_op_kind::kCallable
                | object_is_op_kind::kConstructor
                | object_is_op_kind::kDetectableCallable
                | object_is_op_kind::kInternalizedString
                | object_is_op_kind::kReceiver
                | object_is_op_kind::kReceiverOrNullOrUndefined
                | object_is_op_kind::kString
                | object_is_op_kind::kStringOrStringWrapper
                | object_is_op_kind::kStringOrOddball
                | object_is_op_kind::kSymbol
                | object_is_op_kind::kUndetectable
                | object_is_op_kind::kNonCallable
                | object_is_op_kind::kNumber
                | object_is_op_kind::kNumberOrUndefined
                | object_is_op_kind::kNumberFitsInt32
                | object_is_op_kind::kNumberOrBigInt => {
                    if kind == object_is_op_kind::kSmi {
                        match Assembler_ee4f::DecideObjectIsSmi(Self::Asm(this), input) {
                            is_smi_decision::kTrue => {
                                return AssemblerOpInterface_9451::Word32Constant(
                                    &raw mut (*Self::Asm(this))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    1,
                                )
                                .base;
                            }
                            is_smi_decision::kFalse => {
                                return AssemblerOpInterface_9451::Word32Constant(
                                    &raw mut (*Self::Asm(this))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    0,
                                )
                                .base;
                            }
                            is_smi_decision::kUnknown => break 'no_change,
                            _ => {}
                        }
                    }
                    if matches!(
                        kind,
                        object_is_op_kind::kSmi
                            | object_is_op_kind::kArrayBufferView
                            | object_is_op_kind::kBigInt
                            | object_is_op_kind::kBigInt64
                            | object_is_op_kind::kCallable
                            | object_is_op_kind::kConstructor
                            | object_is_op_kind::kDetectableCallable
                            | object_is_op_kind::kInternalizedString
                            | object_is_op_kind::kReceiver
                            | object_is_op_kind::kReceiverOrNullOrUndefined
                            | object_is_op_kind::kString
                            | object_is_op_kind::kStringOrStringWrapper
                            | object_is_op_kind::kStringOrOddball
                            | object_is_op_kind::kSymbol
                            | object_is_op_kind::kUndetectable
                            | object_is_op_kind::kNonCallable
                    ) {
                        match Assembler_ee4f::DecideObjectIsSmi(Self::Asm(this), input) {
                            is_smi_decision::kTrue => {
                                return AssemblerOpInterface_9451::Word32Constant(
                                    &raw mut (*Self::Asm(this))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    0,
                                )
                                .base;
                            }
                            is_smi_decision::kFalse | is_smi_decision::kUnknown => break 'no_change,
                            _ => {}
                        }
                    }
                    match Assembler_ee4f::DecideObjectIsSmi(Self::Asm(this), input) {
                        is_smi_decision::kTrue => {
                            return AssemblerOpInterface_9451::Word32Constant(
                                &raw mut (*Self::Asm(this))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                1,
                            )
                            .base;
                        }
                        is_smi_decision::kFalse | is_smi_decision::kUnknown => break 'no_change,
                        _ => {}
                    }
                }
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        UniformReducerAdapter_2e55::ReduceObjectIs_V_Object_Kind_InputAssumptions(
            this as *mut UniformReducerAdapter_2e55,
            input,
            kind,
            input_assumptions,
        )
    }
}

impl SimplifiedOptimizationReducer_a98b {
    #[inline]
    pub unsafe fn ReduceWordBinopDeoptOnOverflow(
        this: *mut Self,
        left: V_Word,
        right: V_Word,
        frame_state: V_EagerFrameState,
        kind: WordBinopDeoptOnOverflowOp_Kind,
        rep: WordRepresentation,
        feedback: FeedbackSource,
        mode: CheckForMinusZeroMode,
    ) -> V_Word {
        let mut right_cst: i32 = 0;
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if WordBinopDeoptOnOverflowOp::IsCommutative(kind)
                && (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Word(left))
                && !(*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Word(right))
            {
                return AssemblerOpInterface_531a::WordBinopDeoptOnOverflow(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                    right,
                    left,
                    frame_state,
                    kind,
                    rep,
                    feedback,
                    mode,
                );
            }
            // Trying to remove unnecessary checks for minus 0 in multiplications. Note
            // that the only way to get a -0 here is if we have a negative number
            // multiplied by 0.
            if mode == check_for_minus_zero_mode::kCheckForMinusZero
                && kind == word_binop_deopt_on_overflow_op_kind::kSignedMul
            {
                let mut cst: i32 = 0;
                if ((*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V_Any::new_Word(left), &raw mut cst)
                    && cst > 0)
                    || ((*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V_Any::new_Word(right), &raw mut cst)
                        && cst > 0)
                {
                    // At least one side is strictly positive ==> this multiplication cannot
                    // produce -0.
                    return AssemblerOpInterface_531a::WordBinopDeoptOnOverflow(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base,
                        left,
                        right,
                        frame_state,
                        kind,
                        rep,
                        feedback,
                        check_for_minus_zero_mode::kDontCheckForMinusZero,
                    );
                }
            }
            // TODO(dmercadier): consider also supporting Word64 rep for this
            // optimization.
            if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base)
                && kind == word_binop_deopt_on_overflow_op_kind::kSignedAdd
                && (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V_Any::new_Word(right), &raw mut right_cst)
            {
                // (x + a) + b => x + (a + b) where a and b are constants and have the
                // same sign.
                let left_input: *const WordBinopDeoptOnOverflowOp =
                    (*(*this).matcher_).TryCast_9d79(V_AnyOrNone::new_Word(left));
                if !left_input.is_null() {
                    let mut left_cst: i32 = 0;
                    if (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(
                        V_Any::new_Word(WordBinopDeoptOnOverflowOp::right_Word(left_input)),
                        &raw mut left_cst,
                    ) && (right_cst >= 0) == (left_cst >= 0)
                    {
                        let mut left_plus_right: i32 = 0;
                        let overflow = SignedAddOverflow32(left_cst, right_cst, &raw mut left_plus_right);
                        if !overflow {
                            return V_Word::new_OpIndex(AssemblerOpInterface_531a::Word32SignedAddDeoptOnOverflow(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_6ba4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(WordBinopDeoptOnOverflowOp::left_Word32(left_input)),
                                ConstOrV_Word32_u32::new(left_plus_right as u32),
                                frame_state,
                                feedback,
                                check_for_minus_zero_mode::kDontCheckForMinusZero,
                            ));
                        }
                    }
                }
            }
        }
        V_Word::new_OpIndex(UniformReducerAdapter_a5ea::ReduceWordBinopDeoptOnOverflow_V_Word_V_Word_8f0c(
            this as *mut UniformReducerAdapter_a5ea,
            left,
            right,
            frame_state,
            kind,
            rep,
            feedback,
            mode,
        ))
    }
}

impl SimplifiedOptimizationReducer_ea87 {
    #[inline]
    pub unsafe fn ReduceWordBinopDeoptOnOverflow(
        this: *mut Self,
        left: V_Word,
        right: V_Word,
        frame_state: V_EagerFrameState,
        kind: WordBinopDeoptOnOverflowOp_Kind,
        rep: WordRepresentation,
        feedback: FeedbackSource,
        mode: CheckForMinusZeroMode,
    ) -> V_Word {
        let mut right_cst: i32 = 0;
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if WordBinopDeoptOnOverflowOp::IsCommutative(kind)
                && (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Word(left))
                && !(*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Word(right))
            {
                return AssemblerOpInterface_62f8::WordBinopDeoptOnOverflow(
                    &raw mut (*Self::Asm(this))
                        .base_BlockOriginTrackingReducer_7550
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
                    right,
                    left,
                    frame_state,
                    kind,
                    rep,
                    feedback,
                    mode,
                );
            }
            // Trying to remove unnecessary checks for minus 0 in multiplications. Note
            // that the only way to get a -0 here is if we have a negative number
            // multiplied by 0.
            if mode == check_for_minus_zero_mode::kCheckForMinusZero
                && kind == word_binop_deopt_on_overflow_op_kind::kSignedMul
            {
                let mut cst: i32 = 0;
                if ((*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V_Any::new_Word(left), &raw mut cst)
                    && cst > 0)
                    || ((*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V_Any::new_Word(right), &raw mut cst)
                        && cst > 0)
                {
                    // At least one side is strictly positive ==> this multiplication cannot
                    // produce -0.
                    return AssemblerOpInterface_62f8::WordBinopDeoptOnOverflow(
                        &raw mut (*Self::Asm(this))
                            .base_BlockOriginTrackingReducer_7550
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
                        left,
                        right,
                        frame_state,
                        kind,
                        rep,
                        feedback,
                        check_for_minus_zero_mode::kDontCheckForMinusZero,
                    );
                }
            }
            // TODO(dmercadier): consider also supporting Word64 rep for this
            // optimization.
            if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base)
                && kind == word_binop_deopt_on_overflow_op_kind::kSignedAdd
                && (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V_Any::new_Word(right), &raw mut right_cst)
            {
                // (x + a) + b => x + (a + b) where a and b are constants and have the
                // same sign.
                let left_input: *const WordBinopDeoptOnOverflowOp =
                    (*(*this).matcher_).TryCast_9d79(V_AnyOrNone::new_Word(left));
                if !left_input.is_null() {
                    let mut left_cst: i32 = 0;
                    if (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(
                        V_Any::new_Word(WordBinopDeoptOnOverflowOp::right_Word(left_input)),
                        &raw mut left_cst,
                    ) && (right_cst >= 0) == (left_cst >= 0)
                    {
                        let mut left_plus_right: i32 = 0;
                        let overflow = SignedAddOverflow32(left_cst, right_cst, &raw mut left_plus_right);
                        if !overflow {
                            return V_Word::new_OpIndex(AssemblerOpInterface_62f8::Word32SignedAddDeoptOnOverflow(
                                &raw mut (*Self::Asm(this))
                                    .base_BlockOriginTrackingReducer_7550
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
                                ConstOrV_Word32_u32::new_Word32(WordBinopDeoptOnOverflowOp::left_Word32(left_input)),
                                ConstOrV_Word32_u32::new(left_plus_right as u32),
                                frame_state,
                                feedback,
                                check_for_minus_zero_mode::kDontCheckForMinusZero,
                            ));
                        }
                    }
                }
            }
        }
        V_Word::new_OpIndex(UniformReducerAdapter_cdc9::ReduceWordBinopDeoptOnOverflow_V_Word_V_Word_68b6(
            this as *mut UniformReducerAdapter_cdc9,
            left,
            right,
            frame_state,
            kind,
            rep,
            feedback,
            mode,
        ))
    }
}

impl SimplifiedOptimizationReducer_52fc {
    #[inline]
    pub unsafe fn ReduceWordBinopDeoptOnOverflow(
        this: *mut Self,
        left: V_Word,
        right: V_Word,
        frame_state: V_EagerFrameState,
        kind: WordBinopDeoptOnOverflowOp_Kind,
        rep: WordRepresentation,
        feedback: FeedbackSource,
        mode: CheckForMinusZeroMode,
    ) -> V_Word {
        let mut right_cst: i32 = 0;
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if WordBinopDeoptOnOverflowOp::IsCommutative(kind)
                && (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Word(left))
                && !(*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Word(right))
            {
                return AssemblerOpInterface_9451::WordBinopDeoptOnOverflow(
                    &raw mut (*Self::Asm(this))
                        .base_ExplicitTruncationReducer_14fc
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    right,
                    left,
                    frame_state,
                    kind,
                    rep,
                    feedback,
                    mode,
                );
            }
            // Trying to remove unnecessary checks for minus 0 in multiplications. Note
            // that the only way to get a -0 here is if we have a negative number
            // multiplied by 0.
            if mode == check_for_minus_zero_mode::kCheckForMinusZero
                && kind == word_binop_deopt_on_overflow_op_kind::kSignedMul
            {
                let mut cst: i32 = 0;
                if ((*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V_Any::new_Word(left), &raw mut cst)
                    && cst > 0)
                    || ((*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V_Any::new_Word(right), &raw mut cst)
                        && cst > 0)
                {
                    // At least one side is strictly positive ==> this multiplication cannot
                    // produce -0.
                    return AssemblerOpInterface_9451::WordBinopDeoptOnOverflow(
                        &raw mut (*Self::Asm(this))
                            .base_ExplicitTruncationReducer_14fc
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        left,
                        right,
                        frame_state,
                        kind,
                        rep,
                        feedback,
                        check_for_minus_zero_mode::kDontCheckForMinusZero,
                    );
                }
            }
            // TODO(dmercadier): consider also supporting Word64 rep for this
            // optimization.
            if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base)
                && kind == word_binop_deopt_on_overflow_op_kind::kSignedAdd
                && (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V_Any::new_Word(right), &raw mut right_cst)
            {
                // (x + a) + b => x + (a + b) where a and b are constants and have the
                // same sign.
                let left_input: *const WordBinopDeoptOnOverflowOp =
                    (*(*this).matcher_).TryCast_9d79(V_AnyOrNone::new_Word(left));
                if !left_input.is_null() {
                    let mut left_cst: i32 = 0;
                    if (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(
                        V_Any::new_Word(WordBinopDeoptOnOverflowOp::right_Word(left_input)),
                        &raw mut left_cst,
                    ) && (right_cst >= 0) == (left_cst >= 0)
                    {
                        let mut left_plus_right: i32 = 0;
                        let overflow = SignedAddOverflow32(left_cst, right_cst, &raw mut left_plus_right);
                        if !overflow {
                            return V_Word::new_OpIndex(AssemblerOpInterface_9451::Word32SignedAddDeoptOnOverflow(
                                &raw mut (*Self::Asm(this))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(WordBinopDeoptOnOverflowOp::left_Word32(left_input)),
                                ConstOrV_Word32_u32::new(left_plus_right as u32),
                                frame_state,
                                feedback,
                                check_for_minus_zero_mode::kDontCheckForMinusZero,
                            ));
                        }
                    }
                }
            }
        }
        V_Word::new_OpIndex(UniformReducerAdapter_2e55::ReduceWordBinopDeoptOnOverflow_V_Word_V_Word_2731(
            this as *mut UniformReducerAdapter_2e55,
            left,
            right,
            frame_state,
            kind,
            rep,
            feedback,
            mode,
        ))
    }
}
