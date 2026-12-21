// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-type-hint-lowering.cc, src/compiler/js-type-hint-lowering.h

use crate::lib::type_traits::CallWithMonostate;
use crate::lib::utility::swap_mut;
use crate::lib::variant::{get_3, monostate, visit_monostate};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::logging::unreachable;
use crate::src::common::globals::TypeOfFeedback;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::FeedbackVectorRef;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::{EmbeddedHintParameter, embedded_hint_parameter_of};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{BigIntOperationHint, NumberOperationHint, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint};
use crate::src::utils::utils::FeedbackSlot;
use rt::{Place as _, Ptr, Text as _};

/// The type-hint lowering consumes feedback about high-level operations in order
/// to potentially emit nodes using speculative simplified operators in favor of
/// the generic JavaScript operators.
///
/// This lowering is implemented as an early reduction and can be applied before
/// nodes are placed into the initial graph. It provides the ability to shortcut
/// the JavaScript-level operators and directly emit simplified-level operators
/// even during initial graph building. This is the reason this lowering doesn't
/// follow the interface of the reducer framework used after graph construction.
/// The result of the lowering is encapsulated in
/// {the JSTypeHintLowering::LoweringResult} class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypeHintLowering {
    pub broker: Ptr<JSHeapBroker>,
    pub jsgraph: Ptr<JSGraph>,
    pub flags: Flags<JSTypeHintLoweringFlag, u32>,
    pub feedback_vector: FeedbackVectorRef,
}

/// Flags that control the mode of operation.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSTypeHintLoweringFlag {
    NoFlags = 0,
    BailoutOnUninitialized = 1 << 1,
}

/// {LoweringResult} describes the result of lowering. The following outcomes
/// are possible:
///
/// - operation was lowered to a side-effect-free operation, the resulting
///   value, effect and control can be obtained by the {value}, {effect} and
///   {control} methods.
///
/// - operation was lowered to a graph exit (deoptimization). The caller
///   should connect {effect} and {control} nodes to the end.
///
/// - no lowering happened. The caller needs to create the generic version
///   of the operation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoweringResult {
    pub kind: LoweringResultKind,
    pub value: Ptr<Node>,
    pub effect: Ptr<Node>,
    pub control: Ptr<Node>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LoweringResultKind {
    NoChange,
    SideEffectFree,
    Exit,
}

impl LoweringResult {
    #[inline]
    pub unsafe fn value(&self) -> Ptr<Node> { self.value }

    #[inline]
    pub unsafe fn effect(&self) -> Ptr<Node> { self.effect }

    #[inline]
    pub unsafe fn control(&self) -> Ptr<Node> { self.control }

    #[inline]
    pub unsafe fn is_exit(&self) -> bool { matches!(self.kind, LoweringResultKind::Exit) }

    #[inline]
    pub unsafe fn is_side_effect_free(&self) -> bool { matches!(self.kind, LoweringResultKind::SideEffectFree) }

    #[inline]
    // DCHECK_NOT_NULL(effect);
    // DCHECK_NOT_NULL(control);
    // DCHECK(value->op()->has_property(Operator::NoThrow));
    pub unsafe fn side_effect_free(value: Ptr<Node>, effect: Ptr<Node>, control: Ptr<Node>) -> Self {
        Self::new(LoweringResultKind::SideEffectFree, value, effect, control)
    }

    #[inline]
    pub unsafe fn no_change() -> Self { Self::new(LoweringResultKind::NoChange, Ptr::null(), Ptr::null(), Ptr::null()) }

    #[inline]
    pub unsafe fn exit(control: Ptr<Node>) -> Self {
        Self::new(LoweringResultKind::Exit, Ptr::null(), Ptr::null(), control)
    }

    #[inline]
    pub unsafe fn new(kind: LoweringResultKind, value: Ptr<Node>, effect: Ptr<Node>, control: Ptr<Node>) -> Self {
        Self { kind, value, effect, control }
    }
}

impl JSTypeHintLowering {
    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn flags(&self) -> Flags<JSTypeHintLoweringFlag, u32> { self.flags }

    #[inline]
    pub unsafe fn feedback_vector(&self) -> FeedbackVectorRef { self.feedback_vector }
}

pub unsafe fn binary_operation_hint_to_number_operation_hint(
    binop_hint: BinaryOperationHint,
    number_hint: Ptr<NumberOperationHint>,
) -> bool {
    match binop_hint {
        BinaryOperationHint::SignedSmall => {
            *number_hint.m() = NumberOperationHint::SignedSmall;
            return true;
        }
        BinaryOperationHint::SignedSmallInputs => {
            *number_hint.m() = NumberOperationHint::SignedSmallInputs;
            return true;
        }
        BinaryOperationHint::AdditiveSafeInteger => {
            *number_hint.m() = if FlagValues::TURBOFAN_ADDITIVE_SAFE_INT_FEEDBACK.to_value() {
                NumberOperationHint::AdditiveSafeInteger
            } else {
                NumberOperationHint::Number
            };
            return true;
        }
        BinaryOperationHint::Number => {
            *number_hint.m() = NumberOperationHint::Number;
            return true;
        }
        BinaryOperationHint::NumberOrOddball => {
            *number_hint.m() = NumberOperationHint::NumberOrOddball;
            return true;
        }
        BinaryOperationHint::Any
        | BinaryOperationHint::None
        | BinaryOperationHint::String
        | BinaryOperationHint::StringOrStringWrapper
        | BinaryOperationHint::BigInt
        | BinaryOperationHint::BigInt64 => {}
    }
    false
}

pub unsafe fn binary_operation_hint_to_bigint_operation_hint(
    binop_hint: BinaryOperationHint,
    bigint_hint: Ptr<BigIntOperationHint>,
) -> bool {
    match binop_hint {
        BinaryOperationHint::SignedSmall
        | BinaryOperationHint::SignedSmallInputs
        | BinaryOperationHint::AdditiveSafeInteger
        | BinaryOperationHint::Number
        | BinaryOperationHint::NumberOrOddball
        | BinaryOperationHint::Any
        | BinaryOperationHint::None
        | BinaryOperationHint::String
        | BinaryOperationHint::StringOrStringWrapper => false,
        BinaryOperationHint::BigInt64 => {
            *bigint_hint.m() = BigIntOperationHint::BigInt64;
            true
        }
        BinaryOperationHint::BigInt => {
            *bigint_hint.m() = BigIntOperationHint::BigInt;
            true
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSpeculativeBinopBuilder {
    pub lowering: Ptr<JSTypeHintLowering>,
    pub op: Ptr<Operator>,
    pub left: Ptr<Node>,
    pub right: Ptr<Node>,
    pub effect: Ptr<Node>,
    pub control: Ptr<Node>,
    pub slot: FeedbackSlot,
    pub embedded_hint: EmbeddedHintParameter,
}

impl JSSpeculativeBinopBuilder {
    #[inline]
    pub unsafe fn new(
        lowering: Ptr<JSTypeHintLowering>,
        op: Ptr<Operator>,
        left: Ptr<Node>,
        right: Ptr<Node>,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        slot: FeedbackSlot,
    ) -> Self {
        Self { lowering, op, left, right, effect, control, slot, embedded_hint: EmbeddedHintParameter::invalid() }
    }

    #[inline]
    pub unsafe fn with_embedded_hint(
        lowering: Ptr<JSTypeHintLowering>,
        op: Ptr<Operator>,
        left: Ptr<Node>,
        right: Ptr<Node>,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        embedded_hint: EmbeddedHintParameter,
    ) -> Self {
        Self { lowering, op, left, right, effect, control, slot: FeedbackSlot::invalid(), embedded_hint }
    }

    #[inline]
    pub unsafe fn get_binary_number_operation_hint(&self, hint: Ptr<NumberOperationHint>) -> bool {
        binary_operation_hint_to_number_operation_hint(self.get_binary_operation_hint(), hint)
    }

    #[inline]
    pub unsafe fn get_binary_bigint_operation_hint(&self, hint: Ptr<BigIntOperationHint>) -> bool {
        binary_operation_hint_to_bigint_operation_hint(self.get_binary_operation_hint(), hint)
    }

    #[inline]
    pub unsafe fn get_compare_number_operation_hint(&self, hint: Ptr<NumberOperationHint>) -> bool {
        match self.get_compare_operation_hint() {
            CompareOperationHint::SignedSmall => {
                *hint.m() = NumberOperationHint::SignedSmall;
                return true;
            }
            CompareOperationHint::Number => {
                *hint.m() = NumberOperationHint::Number;
                return true;
            }
            CompareOperationHint::NumberOrBoolean => {
                *hint.m() = NumberOperationHint::NumberOrBoolean;
                return true;
            }
            CompareOperationHint::NumberOrOddball => {
                *hint.m() = NumberOperationHint::NumberOrOddball;
                return true;
            }
            CompareOperationHint::Any
            | CompareOperationHint::None
            | CompareOperationHint::String
            | CompareOperationHint::Symbol
            | CompareOperationHint::BigInt
            | CompareOperationHint::BigInt64
            | CompareOperationHint::Receiver
            | CompareOperationHint::ReceiverOrNullOrUndefined
            | CompareOperationHint::StringOrOddball
            | CompareOperationHint::InternalizedString => {}
        }
        false
    }

    #[inline]
    pub unsafe fn get_compare_bigint_operation_hint(&self, hint: Ptr<BigIntOperationHint>) -> bool {
        match self.get_compare_operation_hint() {
            CompareOperationHint::SignedSmall
            | CompareOperationHint::Number
            | CompareOperationHint::NumberOrBoolean
            | CompareOperationHint::NumberOrOddball
            | CompareOperationHint::Any
            | CompareOperationHint::None
            | CompareOperationHint::String
            | CompareOperationHint::Symbol
            | CompareOperationHint::Receiver
            | CompareOperationHint::ReceiverOrNullOrUndefined
            | CompareOperationHint::StringOrOddball
            | CompareOperationHint::InternalizedString => false,
            CompareOperationHint::BigInt => {
                *hint.m() = BigIntOperationHint::BigInt;
                true
            }
            CompareOperationHint::BigInt64 => {
                *hint.m() = BigIntOperationHint::BigInt64;
                true
            }
        }
    }

    #[inline]
    pub unsafe fn speculative_number_op(&self, hint: NumberOperationHint) -> Ptr<Operator> {
        match IrOpcodeValue::try_from_raw(self.op.opcode() as u32) {
            Some(IrOpcodeValue::JSAdd) => {
                if matches!(hint, NumberOperationHint::SignedSmall) {
                    return self.simplified().speculative_small_integer_add(hint);
                } else if matches!(hint, NumberOperationHint::AdditiveSafeInteger) {
                    return self.simplified().speculative_additive_safe_integer_add(hint);
                } else {
                    return self.simplified().speculative_number_add(hint);
                }
            }
            Some(IrOpcodeValue::JSSubtract) => {
                if matches!(hint, NumberOperationHint::SignedSmall) {
                    return self.simplified().speculative_small_integer_subtract(hint);
                } else if matches!(hint, NumberOperationHint::AdditiveSafeInteger) {
                    return self.simplified().speculative_additive_safe_integer_subtract(hint);
                } else {
                    return self.simplified().speculative_number_subtract(hint);
                }
            }
            Some(IrOpcodeValue::JSMultiply) => return self.simplified().speculative_number_multiply(hint),
            Some(IrOpcodeValue::JSExponentiate) => return self.simplified().speculative_number_pow(hint),
            Some(IrOpcodeValue::JSDivide) => return self.simplified().speculative_number_divide(hint),
            Some(IrOpcodeValue::JSModulus) => return self.simplified().speculative_number_modulus(hint),
            Some(IrOpcodeValue::JSBitwiseAnd) => return self.simplified().speculative_number_bitwise_and(hint),
            Some(IrOpcodeValue::JSBitwiseOr) => return self.simplified().speculative_number_bitwise_or(hint),
            Some(IrOpcodeValue::JSBitwiseXor) => return self.simplified().speculative_number_bitwise_xor(hint),
            Some(IrOpcodeValue::JSShiftLeft) => return self.simplified().speculative_number_shift_left(hint),
            Some(IrOpcodeValue::JSShiftRight) => return self.simplified().speculative_number_shift_right(hint),
            Some(IrOpcodeValue::JSShiftRightLogical) => {
                return self.simplified().speculative_number_shift_right_logical(hint);
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn speculative_bigint_op(&self, hint: BigIntOperationHint) -> Ptr<Operator> {
        match IrOpcodeValue::try_from_raw(self.op.opcode() as u32) {
            Some(IrOpcodeValue::JSAdd) => return self.simplified().speculative_bigint_add(hint),
            Some(IrOpcodeValue::JSSubtract) => return self.simplified().speculative_bigint_subtract(hint),
            Some(IrOpcodeValue::JSMultiply) => return self.simplified().speculative_bigint_multiply(hint),
            Some(IrOpcodeValue::JSDivide) => return self.simplified().speculative_bigint_divide(hint),
            Some(IrOpcodeValue::JSModulus) => return self.simplified().speculative_bigint_modulus(hint),
            Some(IrOpcodeValue::JSBitwiseAnd) => return self.simplified().speculative_bigint_bitwise_and(hint),
            Some(IrOpcodeValue::JSBitwiseOr) => return self.simplified().speculative_bigint_bitwise_or(hint),
            Some(IrOpcodeValue::JSBitwiseXor) => return self.simplified().speculative_bigint_bitwise_xor(hint),
            Some(IrOpcodeValue::JSShiftLeft) => return self.simplified().speculative_bigint_shift_left(hint),
            Some(IrOpcodeValue::JSShiftRight) => return self.simplified().speculative_bigint_shift_right(hint),
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn speculative_number_compare_op(&self, hint: NumberOperationHint) -> Ptr<Operator> {
        match IrOpcodeValue::try_from_raw(self.op.opcode() as u32) {
            Some(IrOpcodeValue::JSEqual) => return self.simplified().speculative_number_equal(hint),
            Some(IrOpcodeValue::JSLessThan) => return self.simplified().speculative_number_less_than(hint),
            Some(IrOpcodeValue::JSGreaterThan) => {
                swap_mut(self.left.p(), self.right.p()); // a > b => b < a
                return self.simplified().speculative_number_less_than(hint);
            }
            Some(IrOpcodeValue::JSLessThanOrEqual) => {
                return self.simplified().speculative_number_less_than_or_equal(hint);
            }
            Some(IrOpcodeValue::JSGreaterThanOrEqual) => {
                swap_mut(self.left.p(), self.right.p()); // a >= b => b <= a
                return self.simplified().speculative_number_less_than_or_equal(hint);
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn speculative_bigint_compare_op(&self, hint: BigIntOperationHint) -> Ptr<Operator> {
        match IrOpcodeValue::try_from_raw(self.op.opcode() as u32) {
            Some(IrOpcodeValue::JSEqual) => return self.simplified().speculative_bigint_equal(hint),
            Some(IrOpcodeValue::JSLessThan) => return self.simplified().speculative_bigint_less_than(hint),
            Some(IrOpcodeValue::JSGreaterThan) => {
                swap_mut(self.left.p(), self.right.p());
                return self.simplified().speculative_bigint_less_than(hint);
            }
            Some(IrOpcodeValue::JSLessThanOrEqual) => {
                return self.simplified().speculative_bigint_less_than_or_equal(hint);
            }
            Some(IrOpcodeValue::JSGreaterThanOrEqual) => {
                swap_mut(self.left.p(), self.right.p());
                return self.simplified().speculative_bigint_less_than_or_equal(hint);
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    // DCHECK_EQ(2, op->value_input_count());
    // DCHECK_EQ(1, op->effect_input_count());
    // DCHECK_EQ(1, op->control_input_count());
    // DCHECK_EQ(false, OperatorProperties::has_frame_state_input(op));
    // DCHECK_EQ(false, OperatorProperties::has_context_input(op));
    // DCHECK_EQ(1, op->effect_output_count());
    // DCHECK_EQ(0, op->control_output_count());
    pub unsafe fn build_speculative_operation(&self, op: Ptr<Operator>) -> Ptr<Node> {
        self.graph().new_node_with_4_nodes(op, self.left, self.right, self.effect, self.control)
    }

    #[inline]
    pub unsafe fn try_build_number_binop(&self) -> Ptr<Node> {
        let mut hint = NumberOperationHint::SignedSmall;
        if self.get_binary_number_operation_hint(hint.p()) {
            let op = self.speculative_number_op(hint);
            let node = self.build_speculative_operation(op);
            return node;
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn try_build_bigint_binop(&self) -> Ptr<Node> {
        let mut hint = BigIntOperationHint::BigInt;
        if self.get_binary_bigint_operation_hint(hint.p()) {
            let op = self.speculative_bigint_op(hint);
            let node = self.build_speculative_operation(op);
            return node;
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn try_build_number_compare(&self) -> Ptr<Node> {
        let mut hint = NumberOperationHint::SignedSmall;
        if self.get_compare_number_operation_hint(hint.p()) {
            // Equality doesn't not perform ToNumber conversions on Oddballs.
            if matches!(hint, NumberOperationHint::NumberOrOddball)
                && self.op.opcode() as i32 == IrOpcodeValue::JSEqual as i32
            {
                return Ptr::null();
            }
            let op = self.speculative_number_compare_op(hint);
            let node = self.build_speculative_operation(op);
            return node;
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn try_build_bigint_compare(&self) -> Ptr<Node> {
        let mut hint = BigIntOperationHint::BigInt;
        if self.get_compare_bigint_operation_hint(hint.p()) {
            let op = self.speculative_bigint_compare_op(hint);
            let node = self.build_speculative_operation(op);
            return node;
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.lowering.jsgraph() }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.jsgraph().graph() }

    #[inline]
    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.jsgraph().simplified() }

    #[inline]
    pub unsafe fn get_binary_operation_hint(&self) -> BinaryOperationHint {
        if self.slot.is_invalid() && !self.embedded_hint.is_invalid() {
            return *get_3::<BinaryOperationHint, _, 2, ()>(self.embedded_hint.hint());
        }
        self.lowering.get_binary_operation_hint(self.slot)
    }

    #[inline]
    pub unsafe fn get_compare_operation_hint(&self) -> CompareOperationHint {
        if self.slot.is_invalid() && !self.embedded_hint.is_invalid() {
            return *get_3::<CompareOperationHint, _, 1, ()>(self.embedded_hint.hint());
        }
        self.lowering.get_compare_operation_hint(self.slot)
    }
}

impl JSTypeHintLowering {
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        jsgraph: Ptr<JSGraph>,
        feedback_vector: FeedbackVectorRef,
        flags: Flags<JSTypeHintLoweringFlag, u32>,
    ) {
        self.m().broker = broker;
        self.m().jsgraph = jsgraph;
        self.m().flags = flags;
        self.m().feedback_vector = feedback_vector;
    }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.jsgraph().isolate() }

    pub unsafe fn get_binary_operation_hint(&self, slot: FeedbackSlot) -> BinaryOperationHint {
        rt::local!(source = FeedbackSource::construct_feedback_vector_ref(self.feedback_vector(), slot));
        self.broker().get_feedback_for_binary_operation(source)
    }

    pub unsafe fn get_compare_operation_hint(&self, slot: FeedbackSlot) -> CompareOperationHint {
        rt::local!(source = FeedbackSource::construct_feedback_vector_ref(self.feedback_vector(), slot));
        self.broker().get_feedback_for_compare_operation(source)
    }

    /// Potential reduction of unary operations (e.g. negation).
    pub unsafe fn reduce_type_of_operation(
        &self,
        op: Ptr<Operator>,
        operand: Ptr<Node>,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        rt::dcheck!(op.opcode() as i32 == IrOpcodeValue::TypeOf as i32);
        let node = self.build_deopt_if_feedback_is_insufficient(
            slot,
            effect,
            control,
            DeoptimizeReason::InsufficientTypeFeedbackForUnaryOperation,
        );
        if !node.is_null() {
            return LoweringResult::exit(node);
        }
        rt::local!(feedback = FeedbackSource::construct_feedback_vector_ref(self.feedback_vector(), slot));
        let hint = self.broker().get_feedback_for_type_of(feedback);
        match hint {
            TypeOfFeedback::NUMBER | TypeOfFeedback::SMI => {
                let check = self.jsgraph().graph().new_node_with_3_nodes(
                    self.jsgraph().simplified().check_number(Ptr::to(&mut FeedbackSource::new())),
                    operand,
                    effect,
                    control,
                );
                let node = self
                    .jsgraph()
                    .constant_no_hole_object_ref(self.broker().number_string().base.base.base.base, self.broker());
                return LoweringResult::side_effect_free(node, check, control);
            }
            TypeOfFeedback::STRING => {
                let check = self.jsgraph().graph().new_node_with_3_nodes(
                    self.jsgraph().simplified().check_string(Ptr::to(&mut FeedbackSource::new())),
                    operand,
                    effect,
                    control,
                );
                let node = self
                    .jsgraph()
                    .constant_no_hole_object_ref(self.broker().string_string().base.base.base.base, self.broker());
                return LoweringResult::side_effect_free(node, check, control);
            }
            TypeOfFeedback::FUNCTION => {
                let condition = self
                    .jsgraph()
                    .graph()
                    .new_node_with_node(self.jsgraph().simplified().object_is_detectable_callable(), operand);
                let check = self.jsgraph().graph().new_node_with_3_nodes(
                    self.jsgraph()
                        .simplified()
                        .check_if(DeoptimizeReason::NotDetectableReceiver, Ptr::to(&mut FeedbackSource::new())),
                    condition,
                    effect,
                    control,
                );
                let node = self
                    .jsgraph()
                    .constant_no_hole_object_ref(self.broker().function_string().base.base.base.base, self.broker());
                return LoweringResult::side_effect_free(node, check, control);
            }
            _ => {}
        }
        LoweringResult::no_change()
    }

    pub unsafe fn reduce_unary_operation_with_embedded_hint(
        &self,
        op: Ptr<Operator>,
        operand: Ptr<Node>,
        effect: Ptr<Node>,
        control: Ptr<Node>,
    ) -> LoweringResult {
        let embedded_hint = *embedded_hint_parameter_of(op);
        let node = self.build_deopt_if_feedback_is_insufficient_embedded_hint_parameter(
            embedded_hint.p(),
            effect,
            control,
            DeoptimizeReason::InsufficientTypeFeedbackForUnaryOperation,
        );
        if !node.is_null() {
            return LoweringResult::exit(node);
        }
        let hint = *get_3::<BinaryOperationHint, _, 2, ()>(embedded_hint.hint());
        match IrOpcodeValue::try_from_raw(op.opcode() as u32) {
            Some(IrOpcodeValue::JSBitwiseNot) => {
                // Lower to a speculative xor with -1 if we have some kind of Number
                // feedback.
                let b = JSSpeculativeBinopBuilder::with_embedded_hint(
                    self.p(),
                    self.jsgraph().javascript().bitwise_xor_binary_operation_hint(hint),
                    operand,
                    self.jsgraph().smi_constant(-1),
                    effect,
                    control,
                    embedded_hint,
                );
                let node = b.try_build_number_binop();
                if !node.is_null() {
                    return LoweringResult::side_effect_free(node, node, control);
                }
            }
            Some(IrOpcodeValue::JSDecrement) => {
                // Lower to a speculative subtraction of 1 if we have some kind of Number
                // feedback.
                let b = JSSpeculativeBinopBuilder::with_embedded_hint(
                    self.p(),
                    self.jsgraph().javascript().subtract_binary_operation_hint(hint),
                    operand,
                    self.jsgraph().smi_constant(1),
                    effect,
                    control,
                    embedded_hint,
                );
                let node = b.try_build_number_binop();
                if !node.is_null() {
                    return LoweringResult::side_effect_free(node, node, control);
                }
            }
            Some(IrOpcodeValue::JSIncrement) => {
                // Lower to a speculative addition of 1 if we have some kind of Number
                // feedback.
                let b = JSSpeculativeBinopBuilder::with_embedded_hint(
                    self.p(),
                    (*self.jsgraph().javascript()).add_binary_operation_hint(hint),
                    operand,
                    self.jsgraph().smi_constant(1),
                    effect,
                    control,
                    embedded_hint,
                );
                let node = b.try_build_number_binop();
                if !node.is_null() {
                    return LoweringResult::side_effect_free(node, node, control);
                }
            }
            Some(IrOpcodeValue::JSNegate) => {
                // Lower to a speculative multiplication with -1 if we have some kind of
                // Number feedback.
                let b = JSSpeculativeBinopBuilder::with_embedded_hint(
                    self.p(),
                    self.jsgraph().javascript().multiply_binary_operation_hint(hint),
                    operand,
                    self.jsgraph().smi_constant(-1),
                    effect,
                    control,
                    embedded_hint,
                );
                let node = b.try_build_number_binop();
                if !node.is_null() {
                    return LoweringResult::side_effect_free(node, node, control);
                }
                if self.jsgraph().machine().is64() && matches!(hint, BinaryOperationHint::BigInt) {
                    let node = self.jsgraph().graph().new_node_with_3_nodes(
                        self.jsgraph().simplified().speculative_bigint_negate(BigIntOperationHint::BigInt),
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

    /// Potential reduction of binary (arithmetic, logical, shift and relational
    /// comparison) operations.
    pub unsafe fn reduce_binary_operation(
        &self,
        op: Ptr<Operator>,
        left: Ptr<Node>,
        right: Ptr<Node>,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        match IrOpcodeValue::try_from_raw(op.opcode() as u32) {
            Some(IrOpcodeValue::JSInstanceOf) => {
                let node = self.build_deopt_if_feedback_is_insufficient(
                    slot,
                    effect,
                    control,
                    DeoptimizeReason::InsufficientTypeFeedbackForCompareOperation,
                );
                if !node.is_null() {
                    return LoweringResult::exit(node);
                }
                // TODO(turbofan): Should we generally support early lowering of
                // JSInstanceOf operators here?
            }
            Some(
                IrOpcodeValue::JSBitwiseOr
                | IrOpcodeValue::JSBitwiseXor
                | IrOpcodeValue::JSBitwiseAnd
                | IrOpcodeValue::JSShiftLeft
                | IrOpcodeValue::JSShiftRight
                | IrOpcodeValue::JSShiftRightLogical
                | IrOpcodeValue::JSAdd
                | IrOpcodeValue::JSSubtract
                | IrOpcodeValue::JSMultiply
                | IrOpcodeValue::JSDivide
                | IrOpcodeValue::JSModulus
                | IrOpcodeValue::JSExponentiate,
            ) => {
                let node = self.build_deopt_if_feedback_is_insufficient(
                    slot,
                    effect,
                    control,
                    DeoptimizeReason::InsufficientTypeFeedbackForBinaryOperation,
                );
                if !node.is_null() {
                    return LoweringResult::exit(node);
                }
                let b = JSSpeculativeBinopBuilder::new(self.p(), op, left, right, effect, control, slot);
                let node = b.try_build_number_binop();
                if !node.is_null() {
                    return LoweringResult::side_effect_free(node, node, control);
                }
                if op.opcode() as i32 != IrOpcodeValue::JSShiftRightLogical as i32
                    && op.opcode() as i32 != IrOpcodeValue::JSExponentiate as i32
                {
                    let node = b.try_build_bigint_binop();
                    if !node.is_null() {
                        return LoweringResult::side_effect_free(node, node, control);
                    }
                }
            }
            _ => {
                unreachable!();
            }
        }
        LoweringResult::no_change()
    }

    pub unsafe fn reduce_binary_operation_with_embedded_hint(
        &self,
        op: Ptr<Operator>,
        left: Ptr<Node>,
        right: Ptr<Node>,
        effect: Ptr<Node>,
        control: Ptr<Node>,
    ) -> LoweringResult {
        match IrOpcodeValue::try_from_raw(op.opcode() as u32) {
            Some(
                IrOpcodeValue::JSEqual
                | IrOpcodeValue::JSLessThan
                | IrOpcodeValue::JSGreaterThan
                | IrOpcodeValue::JSLessThanOrEqual
                | IrOpcodeValue::JSGreaterThanOrEqual,
            ) => {
                let embedded_hint = *embedded_hint_parameter_of(op);
                let node = self.build_deopt_if_feedback_is_insufficient_embedded_hint_parameter(
                    embedded_hint.p(),
                    effect,
                    control,
                    DeoptimizeReason::InsufficientTypeFeedbackForCompareOperation,
                );
                if !node.is_null() {
                    return LoweringResult::exit(node);
                }
                let b = JSSpeculativeBinopBuilder::with_embedded_hint(
                    self.p(),
                    op,
                    left,
                    right,
                    effect,
                    control,
                    embedded_hint,
                );
                let node = b.try_build_number_compare();
                if !node.is_null() {
                    return LoweringResult::side_effect_free(node, node, control);
                }
                let node = b.try_build_bigint_compare();
                if !node.is_null() {
                    return LoweringResult::side_effect_free(node, node, control);
                }
            }
            Some(IrOpcodeValue::JSStrictEqual) => {
                let node = self.build_deopt_if_feedback_is_insufficient_embedded_hint_parameter(
                    embedded_hint_parameter_of(op),
                    effect,
                    control,
                    DeoptimizeReason::InsufficientTypeFeedbackForCompareOperation,
                );
                if !node.is_null() {
                    return LoweringResult::exit(node);
                }
            }
            Some(
                IrOpcodeValue::JSBitwiseOr
                | IrOpcodeValue::JSBitwiseXor
                | IrOpcodeValue::JSBitwiseAnd
                | IrOpcodeValue::JSShiftLeft
                | IrOpcodeValue::JSShiftRight
                | IrOpcodeValue::JSShiftRightLogical
                | IrOpcodeValue::JSAdd
                | IrOpcodeValue::JSSubtract
                | IrOpcodeValue::JSMultiply
                | IrOpcodeValue::JSDivide
                | IrOpcodeValue::JSModulus
                | IrOpcodeValue::JSExponentiate,
            ) => {
                let embedded_hint = *embedded_hint_parameter_of(op);
                let node = self.build_deopt_if_feedback_is_insufficient_embedded_hint_parameter(
                    embedded_hint.p(),
                    effect,
                    control,
                    DeoptimizeReason::InsufficientTypeFeedbackForBinaryOperation,
                );
                if !node.is_null() {
                    return LoweringResult::exit(node);
                }
                let b = JSSpeculativeBinopBuilder::with_embedded_hint(
                    self.p(),
                    op,
                    left,
                    right,
                    effect,
                    control,
                    embedded_hint,
                );
                let node = b.try_build_number_binop();
                if !node.is_null() {
                    return LoweringResult::side_effect_free(node, node, control);
                }
                if op.opcode() as i32 != IrOpcodeValue::JSShiftRightLogical as i32
                    && op.opcode() as i32 != IrOpcodeValue::JSExponentiate as i32
                {
                    let node = b.try_build_bigint_binop();
                    if !node.is_null() {
                        return LoweringResult::side_effect_free(node, node, control);
                    }
                }
            }
            _ => {
                unreachable!();
            }
        }
        LoweringResult::no_change()
    }

    /// Potential reduction to for..in operations
    pub unsafe fn reduce_for_in_next_operation(
        &self,
        receiver: Ptr<Node>,
        cache_array: Ptr<Node>,
        cache_type: Ptr<Node>,
        index: Ptr<Node>,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let node = self.build_deopt_if_feedback_is_insufficient(
            slot,
            effect,
            control,
            DeoptimizeReason::InsufficientTypeFeedbackForForIn,
        );
        if !node.is_null() {
            return LoweringResult::exit(node);
        }
        LoweringResult::no_change()
    }

    pub unsafe fn reduce_for_in_prepare_operation(
        &self,
        enumerator: Ptr<Node>,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let node = self.build_deopt_if_feedback_is_insufficient(
            slot,
            effect,
            control,
            DeoptimizeReason::InsufficientTypeFeedbackForForIn,
        );
        if !node.is_null() {
            return LoweringResult::exit(node);
        }
        LoweringResult::no_change()
    }

    /// Potential reduction to ToNumber operations
    pub unsafe fn reduce_to_number_operation(
        &self,
        input: Ptr<Node>,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        rt::dcheck!(!slot.is_invalid());
        let mut hint = NumberOperationHint::SignedSmall;
        if binary_operation_hint_to_number_operation_hint(self.get_binary_operation_hint(slot), hint.p()) {
            let node = self.jsgraph().graph().new_node_with_3_nodes(
                self.jsgraph().simplified().speculative_to_number(hint, Ptr::to(&mut FeedbackSource::new())),
                input,
                effect,
                control,
            );
            return LoweringResult::side_effect_free(node, node, control);
        }
        LoweringResult::no_change()
    }

    /// Potential reduction of construct operations.
    pub unsafe fn reduce_construct_operation(
        &self,
        op: Ptr<Operator>,
        args: Ptr<Ptr<Node>>,
        arg_count: i32,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        rt::dcheck!(
            op.opcode() as i32 == IrOpcodeValue::JSConstruct as i32
                || op.opcode() as i32 == IrOpcodeValue::JSConstructWithSpread as i32
                || op.opcode() as i32 == IrOpcodeValue::JSConstructForwardAllArgs as i32
        );
        let node = self.build_deopt_if_feedback_is_insufficient(
            slot,
            effect,
            control,
            DeoptimizeReason::InsufficientTypeFeedbackForConstruct,
        );
        if !node.is_null() {
            return LoweringResult::exit(node);
        }
        LoweringResult::no_change()
    }

    /// Potential reduction of property access and call operations.
    pub unsafe fn reduce_get_iterator_operation(
        &self,
        op: Ptr<Operator>,
        receiver: Ptr<Node>,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        load_slot: FeedbackSlot,
        call_slot: FeedbackSlot,
    ) -> LoweringResult {
        rt::dcheck!(IrOpcodeValue::JSGetIterator as i32 == op.opcode() as i32);
        let node = self.build_deopt_if_feedback_is_insufficient(
            load_slot,
            effect,
            control,
            DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess,
        );
        if !node.is_null() {
            return LoweringResult::exit(node);
        }
        LoweringResult::no_change()
    }

    /// Potential reduction of property access operations.
    pub unsafe fn reduce_load_named_operation(
        &self,
        op: Ptr<Operator>,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        rt::dcheck!(
            op.opcode() as i32 == IrOpcodeValue::JSLoadNamed as i32
                || op.opcode() as i32 == IrOpcodeValue::JSLoadNamedFromSuper as i32
        );
        let node = self.build_deopt_if_feedback_is_insufficient(
            slot,
            effect,
            control,
            DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess,
        );
        if !node.is_null() {
            return LoweringResult::exit(node);
        }
        LoweringResult::no_change()
    }

    pub unsafe fn reduce_load_keyed_operation(
        &self,
        op: Ptr<Operator>,
        obj: Ptr<Node>,
        key: Ptr<Node>,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        rt::dcheck!(IrOpcodeValue::JSLoadProperty as i32 == op.opcode() as i32);
        let node = self.build_deopt_if_feedback_is_insufficient(
            slot,
            effect,
            control,
            DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess,
        );
        if !node.is_null() {
            return LoweringResult::exit(node);
        }
        LoweringResult::no_change()
    }

    pub unsafe fn reduce_store_named_operation(
        &self,
        op: Ptr<Operator>,
        obj: Ptr<Node>,
        val: Ptr<Node>,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        rt::dcheck!(
            op.opcode() as i32 == IrOpcodeValue::JSSetNamedProperty as i32
                || op.opcode() as i32 == IrOpcodeValue::JSDefineNamedOwnProperty as i32
        );
        let node = self.build_deopt_if_feedback_is_insufficient(
            slot,
            effect,
            control,
            DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess,
        );
        if !node.is_null() {
            return LoweringResult::exit(node);
        }
        LoweringResult::no_change()
    }

    pub unsafe fn reduce_store_keyed_operation(
        &self,
        op: Ptr<Operator>,
        obj: Ptr<Node>,
        key: Ptr<Node>,
        val: Ptr<Node>,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        rt::dcheck!(
            op.opcode() as i32 == IrOpcodeValue::JSSetKeyedProperty as i32
                || op.opcode() as i32 == IrOpcodeValue::JSStoreInArrayLiteral as i32
                || op.opcode() as i32 == IrOpcodeValue::JSDefineKeyedOwnPropertyInLiteral as i32
                || op.opcode() as i32 == IrOpcodeValue::JSDefineKeyedOwnProperty as i32
        );
        let node = self.build_deopt_if_feedback_is_insufficient(
            slot,
            effect,
            control,
            DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess,
        );
        if !node.is_null() {
            return LoweringResult::exit(node);
        }
        LoweringResult::no_change()
    }

    pub unsafe fn build_deopt_if_feedback_is_insufficient(
        &self,
        slot: FeedbackSlot,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        reason: DeoptimizeReason,
    ) -> Ptr<Node> {
        if bitand_4(self.flags(), JSTypeHintLoweringFlag::BailoutOnUninitialized).not() {
            return Ptr::null();
        }
        rt::local!(source = FeedbackSource::construct_feedback_vector_ref(self.feedback_vector(), slot));
        if !self.broker().feedback_is_insufficient(source) {
            return Ptr::null();
        }
        let deoptimize = self.jsgraph().graph().new_node_with_3_nodes(
            self.jsgraph().common().deoptimize(reason, Ptr::to(&mut FeedbackSource::new())),
            self.jsgraph().dead(),
            effect,
            control,
        );
        let frame_state = NodeProperties::find_frame_state_before(deoptimize, self.jsgraph().dead());
        deoptimize.replace_input(0, frame_state);
        deoptimize
    }

    pub unsafe fn build_deopt_if_feedback_is_insufficient_embedded_hint_parameter(
        &self,
        embedded_hint: Ptr<EmbeddedHintParameter>,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        reason: DeoptimizeReason,
    ) -> Ptr<Node> {
        if bitand_4(self.flags(), JSTypeHintLoweringFlag::BailoutOnUninitialized).not() {
            return Ptr::null();
        }
        let feedback_is_sufficient = visit_monostate(
            Ptr::to(&mut BuildDeoptIfFeedbackIsInsufficientClosure { _empty: 0 }),
            embedded_hint.hint(),
        );
        if feedback_is_sufficient {
            return Ptr::null();
        }
        let deoptimize = self.jsgraph().graph().new_node_with_3_nodes(
            self.jsgraph().common().deoptimize(reason, Ptr::to(&mut FeedbackSource::new())),
            self.jsgraph().dead(),
            effect,
            control,
        );
        let frame_state = NodeProperties::find_frame_state_before(deoptimize, self.jsgraph().dead());
        deoptimize.replace_input(0, frame_state);
        deoptimize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildDeoptIfFeedbackIsInsufficientClosure {
    pub _empty: u8,
}

impl BuildDeoptIfFeedbackIsInsufficientClosure {
    #[inline]
    pub unsafe fn call_monostate(&self, h: monostate) -> bool { false }

    #[inline]
    pub unsafe fn call_binary_operation_hint(&self, h: BinaryOperationHint) -> bool {
        !matches!(h, BinaryOperationHint::None)
    }

    #[inline]
    pub unsafe fn call_compare_operation_hint(&self, h: CompareOperationHint) -> bool {
        !matches!(h, CompareOperationHint::None)
    }
}

rt::forward!(BuildDeoptIfFeedbackIsInsufficientClosure as CallWithMonostate<monostate>: call(&self, h: monostate) -> bool = Self::call_monostate);
rt::forward!(BuildDeoptIfFeedbackIsInsufficientClosure as CallWithMonostate<BinaryOperationHint>: call(&self, h: BinaryOperationHint) -> bool = Self::call_binary_operation_hint);
rt::forward!(BuildDeoptIfFeedbackIsInsufficientClosure as CallWithMonostate<CompareOperationHint>: call(&self, h: CompareOperationHint) -> bool = Self::call_compare_operation_hint);
