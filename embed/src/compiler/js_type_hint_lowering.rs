// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-type-hint-lowering.cc, src/compiler/js-type-hint-lowering.h
// What libv8.so has in another form than src/compiler/js_type_hint_lowering.rs, or alone.

use super::*;
use crate::lib::variant::{VariantBinaryOperationHint, get_3};
use crate::src::base::logging::unreachable;

impl JSSpeculativeBinopBuilder {
    #[inline]
    pub unsafe fn get_binary_operation_hint(this: *mut Self) -> BinaryOperationHint {
        if (*this).slot.is_invalid() && !EmbeddedHintParameter::is_invalid(&raw const (*this).embedded_hint) {
            return *get_3::<VariantBinaryOperationHint, BinaryOperationHint, 2>(EmbeddedHintParameter::hint(
                &raw const (*this).embedded_hint,
            ));
        }
        JSTypeHintLowering::get_binary_operation_hint((*this).lowering, (*this).slot)
    }

    #[inline]
    pub unsafe fn get_compare_operation_hint(this: *mut Self) -> CompareOperationHint {
        if (*this).slot.is_invalid() && !EmbeddedHintParameter::is_invalid(&raw const (*this).embedded_hint) {
            return *get_3::<VariantBinaryOperationHint, CompareOperationHint, 1>(EmbeddedHintParameter::hint(
                &raw const (*this).embedded_hint,
            ));
        }
        JSTypeHintLowering::get_compare_operation_hint((*this).lowering, (*this).slot)
    }
}

impl JSTypeHintLowering {
    pub unsafe fn reduce_unary_operation_with_embedded_hint(
        this: *const Self,
        op: *const Operator,
        operand: *mut Node,
        effect: *mut Node,
        control: *mut Node,
    ) -> LoweringResult {
        let embedded_hint = *embedded_hint_parameter_of(op);
        let node = Self::build_deopt_if_feedback_is_insufficient_embedded_hint_parameter(
            this,
            &raw const embedded_hint,
            effect,
            control,
            DeoptimizeReason::InsufficientTypeFeedbackForUnaryOperation,
        );
        if !node.is_null() {
            return LoweringResult::exit(node);
        }
        let hint = *get_3::<VariantBinaryOperationHint, BinaryOperationHint, 2>(EmbeddedHintParameter::hint(
            &raw const embedded_hint,
        ));
        match IrOpcodeValue::try_from_raw(Operator::opcode(op) as u32) {
            Some(IrOpcodeValue::JSBitwiseNot) => {
                // Lower to a speculative xor with -1 if we have some kind of Number
                // feedback.
                let mut b = JSSpeculativeBinopBuilder::with_embedded_hint(
                    this,
                    JSOperatorBuilder::bitwise_xor_binary_operation_hint(
                        JSGraph::javascript(Self::jsgraph(this)),
                        hint,
                    ),
                    operand,
                    JSGraph::smi_constant(Self::jsgraph(this), -1),
                    effect,
                    control,
                    embedded_hint,
                );
                let node = JSSpeculativeBinopBuilder::try_build_number_binop(&raw mut b);
                if !node.is_null() {
                    return LoweringResult::side_effect_free(node, node, control);
                }
            }
            Some(IrOpcodeValue::JSDecrement) => {
                // Lower to a speculative subtraction of 1 if we have some kind of Number
                // feedback.
                let mut b = JSSpeculativeBinopBuilder::with_embedded_hint(
                    this,
                    JSOperatorBuilder::subtract_binary_operation_hint(JSGraph::javascript(Self::jsgraph(this)), hint),
                    operand,
                    JSGraph::smi_constant(Self::jsgraph(this), 1),
                    effect,
                    control,
                    embedded_hint,
                );
                let node = JSSpeculativeBinopBuilder::try_build_number_binop(&raw mut b);
                if !node.is_null() {
                    return LoweringResult::side_effect_free(node, node, control);
                }
            }
            Some(IrOpcodeValue::JSIncrement) => {
                // Lower to a speculative addition of 1 if we have some kind of Number
                // feedback.
                let mut b = JSSpeculativeBinopBuilder::with_embedded_hint(
                    this,
                    JSOperatorBuilder::add_binary_operation_hint(JSGraph::javascript(Self::jsgraph(this)), hint),
                    operand,
                    JSGraph::smi_constant(Self::jsgraph(this), 1),
                    effect,
                    control,
                    embedded_hint,
                );
                let node = JSSpeculativeBinopBuilder::try_build_number_binop(&raw mut b);
                if !node.is_null() {
                    return LoweringResult::side_effect_free(node, node, control);
                }
            }
            Some(IrOpcodeValue::JSNegate) => {
                // Lower to a speculative multiplication with -1 if we have some kind of
                // Number feedback.
                let mut b = JSSpeculativeBinopBuilder::with_embedded_hint(
                    this,
                    JSOperatorBuilder::multiply_binary_operation_hint(JSGraph::javascript(Self::jsgraph(this)), hint),
                    operand,
                    JSGraph::smi_constant(Self::jsgraph(this), -1),
                    effect,
                    control,
                    embedded_hint,
                );
                let node = JSSpeculativeBinopBuilder::try_build_number_binop(&raw mut b);
                if !node.is_null() {
                    return LoweringResult::side_effect_free(node, node, control);
                }
                if MachineOperatorBuilder::is64(MachineGraph::machine(Self::jsgraph(this) as *const MachineGraph))
                    && matches!(hint, BinaryOperationHint::BigInt)
                {
                    let node = TFGraph::new_node_node_node_operator_3(
                        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                        SimplifiedOperatorBuilder::speculative_bigint_negate(
                            JSGraph::simplified(Self::jsgraph(this)),
                            BigIntOperationHint::BigInt,
                        ),
                        operand,
                        effect,
                        control,
                    );
                    return LoweringResult::side_effect_free(node, node, control);
                }
            }
            _ => {
                unreachable!();
            }
        }
        LoweringResult::no_change()
    }
}
