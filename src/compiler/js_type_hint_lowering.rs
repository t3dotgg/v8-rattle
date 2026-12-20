// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-type-hint-lowering.cc, src/compiler/js-type-hint-lowering.h

use std::ptr;
use crate::lib::type_traits::CallWithArgsAndArgs;
use crate::lib::utility::swap_mut;
use crate::lib::variant::{get_variant, monostate, visit_monostate};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::logging::unreachable;
use crate::src::common::globals::TypeOfFeedback;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::FeedbackVectorRef;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::{EmbeddedHintParameter, JSOperatorBuilder, embedded_hint_parameter_of};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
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
#[cfg(feature = "dchecks")]
use crate::{src::compiler::operator_properties::OperatorProperties};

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
    pub broker: *mut JSHeapBroker,
    pub jsgraph: *mut JSGraph,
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
    pub value: *mut Node,
    pub effect: *mut Node,
    pub control: *mut Node,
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
    pub unsafe fn value(this: *const Self) -> *mut Node { (*this).value }

    #[inline]
    pub unsafe fn effect(this: *const Self) -> *mut Node { (*this).effect }

    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut Node { (*this).control }

    #[inline]
    pub unsafe fn is_exit(this: *const Self) -> bool { matches!((*this).kind, LoweringResultKind::Exit) }

    #[inline]
    pub unsafe fn is_side_effect_free(this: *const Self) -> bool {
        matches!((*this).kind, LoweringResultKind::SideEffectFree)
    }

    #[inline]
    // DCHECK_NOT_NULL(effect);
    // DCHECK_NOT_NULL(control);
    // DCHECK(value->op()->has_property(Operator::NoThrow));
    pub unsafe fn side_effect_free(value: *mut Node, effect: *mut Node, control: *mut Node) -> Self {
        Self::new(LoweringResultKind::SideEffectFree, value, effect, control)
    }

    #[inline]
    pub unsafe fn no_change() -> Self {
        Self::new(LoweringResultKind::NoChange, ptr::null_mut(), ptr::null_mut(), ptr::null_mut())
    }

    #[inline]
    pub unsafe fn exit(control: *mut Node) -> Self {
        Self::new(LoweringResultKind::Exit, ptr::null_mut(), ptr::null_mut(), control)
    }

    #[inline]
    pub unsafe fn new(kind: LoweringResultKind, value: *mut Node, effect: *mut Node, control: *mut Node) -> Self {
        Self { kind, value, effect, control }
    }
}

impl JSTypeHintLowering {
    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags<JSTypeHintLoweringFlag, u32> { (*this).flags }

    #[inline]
    pub unsafe fn feedback_vector(this: *const Self) -> FeedbackVectorRef { (*this).feedback_vector }
}

pub unsafe fn binary_operation_hint_to_number_operation_hint(
    binop_hint: BinaryOperationHint,
    number_hint: *mut NumberOperationHint,
) -> bool {
    match binop_hint {
        BinaryOperationHint::SignedSmall => {
            *number_hint = NumberOperationHint::SignedSmall;
            return true;
        }
        BinaryOperationHint::SignedSmallInputs => {
            *number_hint = NumberOperationHint::SignedSmallInputs;
            return true;
        }
        BinaryOperationHint::AdditiveSafeInteger => {
            *number_hint = if FlagValues::TURBOFAN_ADDITIVE_SAFE_INT_FEEDBACK.to_value() {
                NumberOperationHint::AdditiveSafeInteger
            } else {
                NumberOperationHint::Number
            };
            return true;
        }
        BinaryOperationHint::Number => {
            *number_hint = NumberOperationHint::Number;
            return true;
        }
        BinaryOperationHint::NumberOrOddball => {
            *number_hint = NumberOperationHint::NumberOrOddball;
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
    bigint_hint: *mut BigIntOperationHint,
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
            *bigint_hint = BigIntOperationHint::BigInt64;
            true
        }
        BinaryOperationHint::BigInt => {
            *bigint_hint = BigIntOperationHint::BigInt;
            true
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSpeculativeBinopBuilder {
    pub lowering: *const JSTypeHintLowering,
    pub op: *const Operator,
    pub left: *mut Node,
    pub right: *mut Node,
    pub effect: *mut Node,
    pub control: *mut Node,
    pub slot: FeedbackSlot,
    pub embedded_hint: EmbeddedHintParameter,
}

impl JSSpeculativeBinopBuilder {
    #[inline]
    pub unsafe fn new(
        lowering: *const JSTypeHintLowering,
        op: *const Operator,
        left: *mut Node,
        right: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        slot: FeedbackSlot,
    ) -> Self {
        Self { lowering, op, left, right, effect, control, slot, embedded_hint: EmbeddedHintParameter::invalid() }
    }

    #[inline]
    pub unsafe fn with_embedded_hint(
        lowering: *const JSTypeHintLowering,
        op: *const Operator,
        left: *mut Node,
        right: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        embedded_hint: EmbeddedHintParameter,
    ) -> Self {
        Self { lowering, op, left, right, effect, control, slot: FeedbackSlot::invalid(), embedded_hint }
    }

    #[inline]
    pub unsafe fn get_binary_number_operation_hint(this: *mut Self, hint: *mut NumberOperationHint) -> bool {
        binary_operation_hint_to_number_operation_hint(Self::get_binary_operation_hint(this), hint)
    }

    #[inline]
    pub unsafe fn get_binary_bigint_operation_hint(this: *mut Self, hint: *mut BigIntOperationHint) -> bool {
        binary_operation_hint_to_bigint_operation_hint(Self::get_binary_operation_hint(this), hint)
    }

    #[inline]
    pub unsafe fn get_compare_number_operation_hint(this: *mut Self, hint: *mut NumberOperationHint) -> bool {
        match Self::get_compare_operation_hint(this) {
            CompareOperationHint::SignedSmall => {
                *hint = NumberOperationHint::SignedSmall;
                return true;
            }
            CompareOperationHint::Number => {
                *hint = NumberOperationHint::Number;
                return true;
            }
            CompareOperationHint::NumberOrBoolean => {
                *hint = NumberOperationHint::NumberOrBoolean;
                return true;
            }
            CompareOperationHint::NumberOrOddball => {
                *hint = NumberOperationHint::NumberOrOddball;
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
    pub unsafe fn get_compare_bigint_operation_hint(this: *mut Self, hint: *mut BigIntOperationHint) -> bool {
        match Self::get_compare_operation_hint(this) {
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
                *hint = BigIntOperationHint::BigInt;
                true
            }
            CompareOperationHint::BigInt64 => {
                *hint = BigIntOperationHint::BigInt64;
                true
            }
        }
    }

    #[inline]
    pub unsafe fn speculative_number_op(this: *mut Self, hint: NumberOperationHint) -> *const Operator {
        match IrOpcodeValue::try_from_raw(Operator::opcode((*this).op) as u32) {
            Some(IrOpcodeValue::JSAdd) => {
                if matches!(hint, NumberOperationHint::SignedSmall) {
                    return SimplifiedOperatorBuilder::speculative_small_integer_add(Self::simplified(this), hint);
                } else if matches!(hint, NumberOperationHint::AdditiveSafeInteger) {
                    return SimplifiedOperatorBuilder::speculative_additive_safe_integer_add(
                        Self::simplified(this),
                        hint,
                    );
                } else {
                    return SimplifiedOperatorBuilder::speculative_number_add(Self::simplified(this), hint);
                }
            }
            Some(IrOpcodeValue::JSSubtract) => {
                if matches!(hint, NumberOperationHint::SignedSmall) {
                    return SimplifiedOperatorBuilder::speculative_small_integer_subtract(Self::simplified(this), hint);
                } else if matches!(hint, NumberOperationHint::AdditiveSafeInteger) {
                    return SimplifiedOperatorBuilder::speculative_additive_safe_integer_subtract(
                        Self::simplified(this),
                        hint,
                    );
                } else {
                    return SimplifiedOperatorBuilder::speculative_number_subtract(Self::simplified(this), hint);
                }
            }
            Some(IrOpcodeValue::JSMultiply) => {
                return SimplifiedOperatorBuilder::speculative_number_multiply(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSExponentiate) => {
                return SimplifiedOperatorBuilder::speculative_number_pow(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSDivide) => {
                return SimplifiedOperatorBuilder::speculative_number_divide(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSModulus) => {
                return SimplifiedOperatorBuilder::speculative_number_modulus(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSBitwiseAnd) => {
                return SimplifiedOperatorBuilder::speculative_number_bitwise_and(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSBitwiseOr) => {
                return SimplifiedOperatorBuilder::speculative_number_bitwise_or(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSBitwiseXor) => {
                return SimplifiedOperatorBuilder::speculative_number_bitwise_xor(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSShiftLeft) => {
                return SimplifiedOperatorBuilder::speculative_number_shift_left(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSShiftRight) => {
                return SimplifiedOperatorBuilder::speculative_number_shift_right(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSShiftRightLogical) => {
                return SimplifiedOperatorBuilder::speculative_number_shift_right_logical(Self::simplified(this), hint);
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn speculative_bigint_op(this: *mut Self, hint: BigIntOperationHint) -> *const Operator {
        match IrOpcodeValue::try_from_raw(Operator::opcode((*this).op) as u32) {
            Some(IrOpcodeValue::JSAdd) => {
                return SimplifiedOperatorBuilder::speculative_bigint_add(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSSubtract) => {
                return SimplifiedOperatorBuilder::speculative_bigint_subtract(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSMultiply) => {
                return SimplifiedOperatorBuilder::speculative_bigint_multiply(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSDivide) => {
                return SimplifiedOperatorBuilder::speculative_bigint_divide(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSModulus) => {
                return SimplifiedOperatorBuilder::speculative_bigint_modulus(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSBitwiseAnd) => {
                return SimplifiedOperatorBuilder::speculative_bigint_bitwise_and(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSBitwiseOr) => {
                return SimplifiedOperatorBuilder::speculative_bigint_bitwise_or(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSBitwiseXor) => {
                return SimplifiedOperatorBuilder::speculative_bigint_bitwise_xor(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSShiftLeft) => {
                return SimplifiedOperatorBuilder::speculative_bigint_shift_left(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSShiftRight) => {
                return SimplifiedOperatorBuilder::speculative_bigint_shift_right(Self::simplified(this), hint);
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn speculative_number_compare_op(this: *mut Self, hint: NumberOperationHint) -> *const Operator {
        match IrOpcodeValue::try_from_raw(Operator::opcode((*this).op) as u32) {
            Some(IrOpcodeValue::JSEqual) => {
                return SimplifiedOperatorBuilder::speculative_number_equal(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSLessThan) => {
                return SimplifiedOperatorBuilder::speculative_number_less_than(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSGreaterThan) => {
                swap_mut(&raw mut (*this).left, &raw mut (*this).right); // a > b => b < a
                return SimplifiedOperatorBuilder::speculative_number_less_than(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSLessThanOrEqual) => {
                return SimplifiedOperatorBuilder::speculative_number_less_than_or_equal(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSGreaterThanOrEqual) => {
                swap_mut(&raw mut (*this).left, &raw mut (*this).right); // a >= b => b <= a
                return SimplifiedOperatorBuilder::speculative_number_less_than_or_equal(Self::simplified(this), hint);
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn speculative_bigint_compare_op(this: *mut Self, hint: BigIntOperationHint) -> *const Operator {
        match IrOpcodeValue::try_from_raw(Operator::opcode((*this).op) as u32) {
            Some(IrOpcodeValue::JSEqual) => {
                return SimplifiedOperatorBuilder::speculative_bigint_equal(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSLessThan) => {
                return SimplifiedOperatorBuilder::speculative_bigint_less_than(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSGreaterThan) => {
                swap_mut(&raw mut (*this).left, &raw mut (*this).right);
                return SimplifiedOperatorBuilder::speculative_bigint_less_than(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSLessThanOrEqual) => {
                return SimplifiedOperatorBuilder::speculative_bigint_less_than_or_equal(Self::simplified(this), hint);
            }
            Some(IrOpcodeValue::JSGreaterThanOrEqual) => {
                swap_mut(&raw mut (*this).left, &raw mut (*this).right);
                return SimplifiedOperatorBuilder::speculative_bigint_less_than_or_equal(Self::simplified(this), hint);
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn build_speculative_operation(this: *mut Self, op: *const Operator) -> *mut Node {
        rt::dcheck!(2 == Operator::value_input_count(op));
        rt::dcheck!(1 == Operator::effect_input_count(op));
        rt::dcheck!(1 == Operator::control_input_count(op));
        rt::dcheck!(false == OperatorProperties::has_frame_state_input(op));
        rt::dcheck!(false == OperatorProperties::has_context_input(op));
        rt::dcheck!(1 == Operator::effect_output_count(op));
        rt::dcheck!(0 == Operator::control_output_count(op));
        TFGraph::new_node_with_4_nodes(
            Self::graph(this),
            op,
            (*this).left,
            (*this).right,
            (*this).effect,
            (*this).control,
        )
    }

    #[inline]
    pub unsafe fn try_build_number_binop(this: *mut Self) -> *mut Node {
        let mut hint = NumberOperationHint::SignedSmall;
        if Self::get_binary_number_operation_hint(this, &raw mut hint) {
            let op = Self::speculative_number_op(this, hint);
            let node = Self::build_speculative_operation(this, op);
            return node;
        }
        ptr::null_mut()
    }

    #[inline]
    pub unsafe fn try_build_bigint_binop(this: *mut Self) -> *mut Node {
        let mut hint = BigIntOperationHint::BigInt;
        if Self::get_binary_bigint_operation_hint(this, &raw mut hint) {
            let op = Self::speculative_bigint_op(this, hint);
            let node = Self::build_speculative_operation(this, op);
            return node;
        }
        ptr::null_mut()
    }

    #[inline]
    pub unsafe fn try_build_number_compare(this: *mut Self) -> *mut Node {
        let mut hint = NumberOperationHint::SignedSmall;
        if Self::get_compare_number_operation_hint(this, &raw mut hint) {
            // Equality doesn't not perform ToNumber conversions on Oddballs.
            if matches!(hint, NumberOperationHint::NumberOrOddball)
                && Operator::opcode((*this).op) as i32 == IrOpcodeValue::JSEqual as i32
            {
                return ptr::null_mut();
            }
            let op = Self::speculative_number_compare_op(this, hint);
            let node = Self::build_speculative_operation(this, op);
            return node;
        }
        ptr::null_mut()
    }

    #[inline]
    pub unsafe fn try_build_bigint_compare(this: *mut Self) -> *mut Node {
        let mut hint = BigIntOperationHint::BigInt;
        if Self::get_compare_bigint_operation_hint(this, &raw mut hint) {
            let op = Self::speculative_bigint_compare_op(this, hint);
            let node = Self::build_speculative_operation(this, op);
            return node;
        }
        ptr::null_mut()
    }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { JSTypeHintLowering::jsgraph((*this).lowering) }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified(Self::jsgraph(this))
    }

    #[inline]
    pub unsafe fn get_binary_operation_hint(this: *mut Self) -> BinaryOperationHint {
        if (*this).slot.is_invalid() && !EmbeddedHintParameter::is_invalid(&raw const (*this).embedded_hint) {
            return *get_variant::<BinaryOperationHint, _, _, 2>(EmbeddedHintParameter::hint(
                &raw const (*this).embedded_hint,
            ));
        }
        JSTypeHintLowering::get_binary_operation_hint((*this).lowering, (*this).slot)
    }

    #[inline]
    pub unsafe fn get_compare_operation_hint(this: *mut Self) -> CompareOperationHint {
        if (*this).slot.is_invalid() && !EmbeddedHintParameter::is_invalid(&raw const (*this).embedded_hint) {
            return *get_variant::<CompareOperationHint, _, _, 1>(EmbeddedHintParameter::hint(
                &raw const (*this).embedded_hint,
            ));
        }
        JSTypeHintLowering::get_compare_operation_hint((*this).lowering, (*this).slot)
    }
}

impl JSTypeHintLowering {
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        jsgraph: *mut JSGraph,
        feedback_vector: FeedbackVectorRef,
        flags: Flags<JSTypeHintLoweringFlag, u32>,
    ) {
        (*this).broker = broker;
        (*this).jsgraph = jsgraph;
        (*this).flags = flags;
        (*this).feedback_vector = feedback_vector;
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate(Self::jsgraph(this)) }

    pub unsafe fn get_binary_operation_hint(this: *const Self, slot: FeedbackSlot) -> BinaryOperationHint {
        rt::local!(source = FeedbackSource::construct_feedback_vector_ref(Self::feedback_vector(this), slot));
        JSHeapBroker::get_feedback_for_binary_operation(Self::broker(this), source)
    }

    pub unsafe fn get_compare_operation_hint(this: *const Self, slot: FeedbackSlot) -> CompareOperationHint {
        rt::local!(source = FeedbackSource::construct_feedback_vector_ref(Self::feedback_vector(this), slot));
        JSHeapBroker::get_feedback_for_compare_operation(Self::broker(this), source)
    }

    /// Potential reduction of unary operations (e.g. negation).
    pub unsafe fn reduce_type_of_operation(
        this: *const Self,
        op: *const Operator,
        operand: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        rt::dcheck!(Operator::opcode(op) as i32 == IrOpcodeValue::TypeOf as i32);
        let node = Self::build_deopt_if_feedback_is_insufficient(
            this,
            slot,
            effect,
            control,
            DeoptimizeReason::InsufficientTypeFeedbackForUnaryOperation,
        );
        if !node.is_null() {
            return LoweringResult::exit(node);
        }
        rt::local!(feedback = FeedbackSource::construct_feedback_vector_ref(Self::feedback_vector(this), slot));
        let hint = JSHeapBroker::get_feedback_for_type_of(Self::broker(this), feedback);
        match hint {
            TypeOfFeedback::NUMBER | TypeOfFeedback::SMI => {
                let check = TFGraph::new_node_with_3_nodes(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    SimplifiedOperatorBuilder::check_number(
                        JSGraph::simplified(Self::jsgraph(this)),
                        &FeedbackSource::new(),
                    ),
                    operand,
                    effect,
                    control,
                );
                let node = JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    JSHeapBroker::number_string(Self::broker(this)).base.base.base.base,
                    Self::broker(this),
                );
                return LoweringResult::side_effect_free(node, check, control);
            }
            TypeOfFeedback::STRING => {
                let check = TFGraph::new_node_with_3_nodes(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    SimplifiedOperatorBuilder::check_string(
                        JSGraph::simplified(Self::jsgraph(this)),
                        &FeedbackSource::new(),
                    ),
                    operand,
                    effect,
                    control,
                );
                let node = JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    JSHeapBroker::string_string(Self::broker(this)).base.base.base.base,
                    Self::broker(this),
                );
                return LoweringResult::side_effect_free(node, check, control);
            }
            TypeOfFeedback::FUNCTION => {
                let condition = TFGraph::new_node_with_node(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    SimplifiedOperatorBuilder::object_is_detectable_callable(JSGraph::simplified(Self::jsgraph(this))),
                    operand,
                );
                let check = TFGraph::new_node_with_3_nodes(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    SimplifiedOperatorBuilder::check_if(
                        JSGraph::simplified(Self::jsgraph(this)),
                        DeoptimizeReason::NotDetectableReceiver,
                        &FeedbackSource::new(),
                    ),
                    condition,
                    effect,
                    control,
                );
                let node = JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    JSHeapBroker::function_string(Self::broker(this)).base.base.base.base,
                    Self::broker(this),
                );
                return LoweringResult::side_effect_free(node, check, control);
            }
            _ => {}
        }
        LoweringResult::no_change()
    }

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
        let hint = *get_variant::<BinaryOperationHint, _, _, 2>(EmbeddedHintParameter::hint(&raw const embedded_hint));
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
                    let node = TFGraph::new_node_with_3_nodes(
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

    /// Potential reduction of binary (arithmetic, logical, shift and relational
    /// comparison) operations.
    pub unsafe fn reduce_binary_operation(
        this: *const Self,
        op: *const Operator,
        left: *mut Node,
        right: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        match IrOpcodeValue::try_from_raw(Operator::opcode(op) as u32) {
            Some(IrOpcodeValue::JSInstanceOf) => {
                let node = Self::build_deopt_if_feedback_is_insufficient(
                    this,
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
                let node = Self::build_deopt_if_feedback_is_insufficient(
                    this,
                    slot,
                    effect,
                    control,
                    DeoptimizeReason::InsufficientTypeFeedbackForBinaryOperation,
                );
                if !node.is_null() {
                    return LoweringResult::exit(node);
                }
                let mut b = JSSpeculativeBinopBuilder::new(this, op, left, right, effect, control, slot);
                let node = JSSpeculativeBinopBuilder::try_build_number_binop(&raw mut b);
                if !node.is_null() {
                    return LoweringResult::side_effect_free(node, node, control);
                }
                if Operator::opcode(op) as i32 != IrOpcodeValue::JSShiftRightLogical as i32
                    && Operator::opcode(op) as i32 != IrOpcodeValue::JSExponentiate as i32
                {
                    let node = JSSpeculativeBinopBuilder::try_build_bigint_binop(&raw mut b);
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
        this: *const Self,
        op: *const Operator,
        left: *mut Node,
        right: *mut Node,
        effect: *mut Node,
        control: *mut Node,
    ) -> LoweringResult {
        match IrOpcodeValue::try_from_raw(Operator::opcode(op) as u32) {
            Some(
                IrOpcodeValue::JSEqual
                | IrOpcodeValue::JSLessThan
                | IrOpcodeValue::JSGreaterThan
                | IrOpcodeValue::JSLessThanOrEqual
                | IrOpcodeValue::JSGreaterThanOrEqual,
            ) => {
                let embedded_hint = *embedded_hint_parameter_of(op);
                let node = Self::build_deopt_if_feedback_is_insufficient_embedded_hint_parameter(
                    this,
                    &raw const embedded_hint,
                    effect,
                    control,
                    DeoptimizeReason::InsufficientTypeFeedbackForCompareOperation,
                );
                if !node.is_null() {
                    return LoweringResult::exit(node);
                }
                let mut b = JSSpeculativeBinopBuilder::with_embedded_hint(
                    this,
                    op,
                    left,
                    right,
                    effect,
                    control,
                    embedded_hint,
                );
                let node = JSSpeculativeBinopBuilder::try_build_number_compare(&raw mut b);
                if !node.is_null() {
                    return LoweringResult::side_effect_free(node, node, control);
                }
                let node = JSSpeculativeBinopBuilder::try_build_bigint_compare(&raw mut b);
                if !node.is_null() {
                    return LoweringResult::side_effect_free(node, node, control);
                }
            }
            Some(IrOpcodeValue::JSStrictEqual) => {
                let node = Self::build_deopt_if_feedback_is_insufficient_embedded_hint_parameter(
                    this,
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
                let node = Self::build_deopt_if_feedback_is_insufficient_embedded_hint_parameter(
                    this,
                    &raw const embedded_hint,
                    effect,
                    control,
                    DeoptimizeReason::InsufficientTypeFeedbackForBinaryOperation,
                );
                if !node.is_null() {
                    return LoweringResult::exit(node);
                }
                let mut b = JSSpeculativeBinopBuilder::with_embedded_hint(
                    this,
                    op,
                    left,
                    right,
                    effect,
                    control,
                    embedded_hint,
                );
                let node = JSSpeculativeBinopBuilder::try_build_number_binop(&raw mut b);
                if !node.is_null() {
                    return LoweringResult::side_effect_free(node, node, control);
                }
                if Operator::opcode(op) as i32 != IrOpcodeValue::JSShiftRightLogical as i32
                    && Operator::opcode(op) as i32 != IrOpcodeValue::JSExponentiate as i32
                {
                    let node = JSSpeculativeBinopBuilder::try_build_bigint_binop(&raw mut b);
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
        this: *const Self,
        receiver: *mut Node,
        cache_array: *mut Node,
        cache_type: *mut Node,
        index: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let node = Self::build_deopt_if_feedback_is_insufficient(
            this,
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
        this: *const Self,
        enumerator: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let node = Self::build_deopt_if_feedback_is_insufficient(
            this,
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
        this: *const Self,
        input: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        rt::dcheck!(!slot.is_invalid());
        let mut hint = NumberOperationHint::SignedSmall;
        if binary_operation_hint_to_number_operation_hint(Self::get_binary_operation_hint(this, slot), &raw mut hint) {
            let node = TFGraph::new_node_with_3_nodes(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                SimplifiedOperatorBuilder::speculative_to_number(
                    JSGraph::simplified(Self::jsgraph(this)),
                    hint,
                    &FeedbackSource::new(),
                ),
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
        this: *const Self,
        op: *const Operator,
        args: *const *mut Node,
        arg_count: i32,
        effect: *mut Node,
        control: *mut Node,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        rt::dcheck!(
            Operator::opcode(op) as i32 == IrOpcodeValue::JSConstruct as i32
                || Operator::opcode(op) as i32 == IrOpcodeValue::JSConstructWithSpread as i32
                || Operator::opcode(op) as i32 == IrOpcodeValue::JSConstructForwardAllArgs as i32
        );
        let node = Self::build_deopt_if_feedback_is_insufficient(
            this,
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
        this: *const Self,
        op: *const Operator,
        receiver: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        load_slot: FeedbackSlot,
        call_slot: FeedbackSlot,
    ) -> LoweringResult {
        rt::dcheck!(IrOpcodeValue::JSGetIterator as i32 == Operator::opcode(op) as i32);
        let node = Self::build_deopt_if_feedback_is_insufficient(
            this,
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
        this: *const Self,
        op: *const Operator,
        effect: *mut Node,
        control: *mut Node,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        rt::dcheck!(
            Operator::opcode(op) as i32 == IrOpcodeValue::JSLoadNamed as i32
                || Operator::opcode(op) as i32 == IrOpcodeValue::JSLoadNamedFromSuper as i32
        );
        let node = Self::build_deopt_if_feedback_is_insufficient(
            this,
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
        this: *const Self,
        op: *const Operator,
        obj: *mut Node,
        key: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        rt::dcheck!(IrOpcodeValue::JSLoadProperty as i32 == Operator::opcode(op) as i32);
        let node = Self::build_deopt_if_feedback_is_insufficient(
            this,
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
        this: *const Self,
        op: *const Operator,
        obj: *mut Node,
        val: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        rt::dcheck!(
            Operator::opcode(op) as i32 == IrOpcodeValue::JSSetNamedProperty as i32
                || Operator::opcode(op) as i32 == IrOpcodeValue::JSDefineNamedOwnProperty as i32
        );
        let node = Self::build_deopt_if_feedback_is_insufficient(
            this,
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
        this: *const Self,
        op: *const Operator,
        obj: *mut Node,
        key: *mut Node,
        val: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        rt::dcheck!(
            Operator::opcode(op) as i32 == IrOpcodeValue::JSSetKeyedProperty as i32
                || Operator::opcode(op) as i32 == IrOpcodeValue::JSStoreInArrayLiteral as i32
                || Operator::opcode(op) as i32 == IrOpcodeValue::JSDefineKeyedOwnPropertyInLiteral as i32
                || Operator::opcode(op) as i32 == IrOpcodeValue::JSDefineKeyedOwnProperty as i32
        );
        let node = Self::build_deopt_if_feedback_is_insufficient(
            this,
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
        this: *const Self,
        slot: FeedbackSlot,
        effect: *mut Node,
        control: *mut Node,
        reason: DeoptimizeReason,
    ) -> *mut Node {
        if bitand_4(Self::flags(this), JSTypeHintLoweringFlag::BailoutOnUninitialized).not() {
            return ptr::null_mut();
        }
        rt::local!(source = FeedbackSource::construct_feedback_vector_ref(Self::feedback_vector(this), slot));
        if !JSHeapBroker::feedback_is_insufficient(Self::broker(this), source) {
            return ptr::null_mut();
        }
        let deoptimize = TFGraph::new_node_with_3_nodes(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            CommonOperatorBuilder::deoptimize(
                MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                reason,
                &FeedbackSource::new(),
            ),
            MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph),
            effect,
            control,
        );
        let frame_state = NodeProperties::find_frame_state_before(
            deoptimize,
            MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph),
        );
        Node::replace_input(deoptimize, 0, frame_state);
        deoptimize
    }

    pub unsafe fn build_deopt_if_feedback_is_insufficient_embedded_hint_parameter(
        this: *const Self,
        embedded_hint: *const EmbeddedHintParameter,
        effect: *mut Node,
        control: *mut Node,
        reason: DeoptimizeReason,
    ) -> *mut Node {
        if bitand_4(Self::flags(this), JSTypeHintLoweringFlag::BailoutOnUninitialized).not() {
            return ptr::null_mut();
        }
        let feedback_is_sufficient = visit_monostate(
            &mut BuildDeoptIfFeedbackIsInsufficientClosure { _empty: 0 },
            EmbeddedHintParameter::hint(embedded_hint),
        );
        if feedback_is_sufficient {
            return ptr::null_mut();
        }
        let deoptimize = TFGraph::new_node_with_3_nodes(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            CommonOperatorBuilder::deoptimize(
                MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                reason,
                &FeedbackSource::new(),
            ),
            MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph),
            effect,
            control,
        );
        let frame_state = NodeProperties::find_frame_state_before(
            deoptimize,
            MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph),
        );
        Node::replace_input(deoptimize, 0, frame_state);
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
    pub unsafe fn call_monostate(this: *const Self, h: monostate) -> bool { false }

    #[inline]
    pub unsafe fn call_binary_operation_hint(this: *const Self, h: BinaryOperationHint) -> bool {
        !matches!(h, BinaryOperationHint::None)
    }

    #[inline]
    pub unsafe fn call_compare_operation_hint(this: *const Self, h: CompareOperationHint) -> bool {
        !matches!(h, CompareOperationHint::None)
    }
}

rt::forward!(BuildDeoptIfFeedbackIsInsufficientClosure as CallWithArgsAndArgs<monostate, bool, monostate, (), 0, 0, 0>: call(this: *const Self, h: monostate) -> bool = Self::call_monostate);
rt::forward!(BuildDeoptIfFeedbackIsInsufficientClosure as CallWithArgsAndArgs<BinaryOperationHint, bool, BinaryOperationHint, (), 0, 0, 0>: call(this: *const Self, h: BinaryOperationHint) -> bool = Self::call_binary_operation_hint);
rt::forward!(BuildDeoptIfFeedbackIsInsufficientClosure as CallWithArgsAndArgs<CompareOperationHint, bool, CompareOperationHint, (), 0, 0, 0>: call(this: *const Self, h: CompareOperationHint) -> bool = Self::call_compare_operation_hint);
