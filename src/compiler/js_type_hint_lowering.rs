// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-type-hint-lowering.cc, src/compiler/js-type-hint-lowering.h

use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__variant::monostate::monostate;
use crate::lib::variant::{get_09a7, get_c176, visit_Lambda_be21};
use crate::src::base::flags::{Flags, base_op_and_T_T_26ac5};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::TypeOfFeedback;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::FeedbackVectorRef;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::{EmbeddedHintParameter, EmbeddedHintParameterOf, JSOperatorBuilder};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{
    BigIntOperationHint, NumberOperationHint, SimplifiedOperatorBuilder, big_int_operation_hint, number_operation_hint,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, deoptimize_reason};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::objects::type_hints::{
    BinaryOperationHint, CompareOperationHint, binary_operation_hint, compare_operation_hint,
};
use crate::src::utils::utils::FeedbackSlot;

pub unsafe fn BinaryOperationHintToNumberOperationHint(
    binop_hint: BinaryOperationHint,
    number_hint: *mut NumberOperationHint,
) -> bool {
    match binop_hint {
        binary_operation_hint::kSignedSmall => {
            *number_hint = number_operation_hint::kSignedSmall;
            return true;
        }
        binary_operation_hint::kSignedSmallInputs => {
            *number_hint = number_operation_hint::kSignedSmallInputs;
            return true;
        }
        binary_operation_hint::kAdditiveSafeInteger => {
            *number_hint = if FlagValues::turbofan_additive_safe_int_feedback.to_bool() {
                number_operation_hint::kAdditiveSafeInteger
            } else {
                number_operation_hint::kNumber
            };
            return true;
        }
        binary_operation_hint::kNumber => {
            *number_hint = number_operation_hint::kNumber;
            return true;
        }
        binary_operation_hint::kNumberOrOddball => {
            *number_hint = number_operation_hint::kNumberOrOddball;
            return true;
        }
        binary_operation_hint::kAny
        | binary_operation_hint::kNone
        | binary_operation_hint::kString
        | binary_operation_hint::kStringOrStringWrapper
        | binary_operation_hint::kBigInt
        | binary_operation_hint::kBigInt64 => {}
        _ => {}
    }
    false
}

pub unsafe fn BinaryOperationHintToBigIntOperationHint(
    binop_hint: BinaryOperationHint,
    bigint_hint: *mut BigIntOperationHint,
) -> bool {
    match binop_hint {
        binary_operation_hint::kSignedSmall
        | binary_operation_hint::kSignedSmallInputs
        | binary_operation_hint::kAdditiveSafeInteger
        | binary_operation_hint::kNumber
        | binary_operation_hint::kNumberOrOddball
        | binary_operation_hint::kAny
        | binary_operation_hint::kNone
        | binary_operation_hint::kString
        | binary_operation_hint::kStringOrStringWrapper => return false,
        binary_operation_hint::kBigInt64 => {
            *bigint_hint = big_int_operation_hint::kBigInt64;
            return true;
        }
        binary_operation_hint::kBigInt => {
            *bigint_hint = big_int_operation_hint::kBigInt;
            return true;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSpeculativeBinopBuilder {
    pub lowering_: *const JSTypeHintLowering,
    pub op_: *const Operator,
    pub left_: *mut Node,
    pub right_: *mut Node,
    pub effect_: *mut Node,
    pub control_: *mut Node,
    pub slot_: FeedbackSlot,
    pub embedded_hint_: EmbeddedHintParameter,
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
        Self {
            lowering_: lowering,
            op_: op,
            left_: left,
            right_: right,
            effect_: effect,
            control_: control,
            slot_: slot,
            embedded_hint_: EmbeddedHintParameter::Invalid(),
        }
    }

    #[inline]
    pub unsafe fn new_EmbeddedHintParameter_ref(
        lowering: *const JSTypeHintLowering,
        op: *const Operator,
        left: *mut Node,
        right: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        embedded_hint: EmbeddedHintParameter,
    ) -> Self {
        Self {
            lowering_: lowering,
            op_: op,
            left_: left,
            right_: right,
            effect_: effect,
            control_: control,
            slot_: FeedbackSlot::Invalid(),
            embedded_hint_: embedded_hint,
        }
    }

    #[inline]
    pub unsafe fn GetBinaryNumberOperationHint(this: *mut Self, hint: *mut NumberOperationHint) -> bool {
        BinaryOperationHintToNumberOperationHint(Self::GetBinaryOperationHint(this), hint)
    }

    #[inline]
    pub unsafe fn GetBinaryBigIntOperationHint(this: *mut Self, hint: *mut BigIntOperationHint) -> bool {
        BinaryOperationHintToBigIntOperationHint(Self::GetBinaryOperationHint(this), hint)
    }

    #[inline]
    pub unsafe fn GetCompareNumberOperationHint(this: *mut Self, hint: *mut NumberOperationHint) -> bool {
        match Self::GetCompareOperationHint(this) {
            compare_operation_hint::kSignedSmall => {
                *hint = number_operation_hint::kSignedSmall;
                return true;
            }
            compare_operation_hint::kNumber => {
                *hint = number_operation_hint::kNumber;
                return true;
            }
            compare_operation_hint::kNumberOrBoolean => {
                *hint = number_operation_hint::kNumberOrBoolean;
                return true;
            }
            compare_operation_hint::kNumberOrOddball => {
                *hint = number_operation_hint::kNumberOrOddball;
                return true;
            }
            compare_operation_hint::kAny
            | compare_operation_hint::kNone
            | compare_operation_hint::kString
            | compare_operation_hint::kSymbol
            | compare_operation_hint::kBigInt
            | compare_operation_hint::kBigInt64
            | compare_operation_hint::kReceiver
            | compare_operation_hint::kReceiverOrNullOrUndefined
            | compare_operation_hint::kStringOrOddball
            | compare_operation_hint::kInternalizedString => {}
            _ => {}
        }
        false
    }

    #[inline]
    pub unsafe fn GetCompareBigIntOperationHint(this: *mut Self, hint: *mut BigIntOperationHint) -> bool {
        match Self::GetCompareOperationHint(this) {
            compare_operation_hint::kSignedSmall
            | compare_operation_hint::kNumber
            | compare_operation_hint::kNumberOrBoolean
            | compare_operation_hint::kNumberOrOddball
            | compare_operation_hint::kAny
            | compare_operation_hint::kNone
            | compare_operation_hint::kString
            | compare_operation_hint::kSymbol
            | compare_operation_hint::kReceiver
            | compare_operation_hint::kReceiverOrNullOrUndefined
            | compare_operation_hint::kStringOrOddball
            | compare_operation_hint::kInternalizedString => return false,
            compare_operation_hint::kBigInt => {
                *hint = big_int_operation_hint::kBigInt;
                return true;
            }
            compare_operation_hint::kBigInt64 => {
                *hint = big_int_operation_hint::kBigInt64;
                return true;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn SpeculativeNumberOp(this: *mut Self, hint: NumberOperationHint) -> *const Operator {
        match Operator::opcode((*this).op_) as IrOpcode_Value {
            IrOpcode::kJSAdd => {
                if hint == number_operation_hint::kSignedSmall {
                    return SimplifiedOperatorBuilder::SpeculativeSmallIntegerAdd(Self::simplified(this), hint);
                } else if hint == number_operation_hint::kAdditiveSafeInteger {
                    return SimplifiedOperatorBuilder::SpeculativeAdditiveSafeIntegerAdd(Self::simplified(this), hint);
                } else {
                    return SimplifiedOperatorBuilder::SpeculativeNumberAdd(Self::simplified(this), hint);
                }
            }
            IrOpcode::kJSSubtract => {
                if hint == number_operation_hint::kSignedSmall {
                    return SimplifiedOperatorBuilder::SpeculativeSmallIntegerSubtract(Self::simplified(this), hint);
                } else if hint == number_operation_hint::kAdditiveSafeInteger {
                    return SimplifiedOperatorBuilder::SpeculativeAdditiveSafeIntegerSubtract(
                        Self::simplified(this),
                        hint,
                    );
                } else {
                    return SimplifiedOperatorBuilder::SpeculativeNumberSubtract(Self::simplified(this), hint);
                }
            }
            IrOpcode::kJSMultiply => {
                return SimplifiedOperatorBuilder::SpeculativeNumberMultiply(Self::simplified(this), hint);
            }
            IrOpcode::kJSExponentiate => {
                return SimplifiedOperatorBuilder::SpeculativeNumberPow(Self::simplified(this), hint);
            }
            IrOpcode::kJSDivide => {
                return SimplifiedOperatorBuilder::SpeculativeNumberDivide(Self::simplified(this), hint);
            }
            IrOpcode::kJSModulus => {
                return SimplifiedOperatorBuilder::SpeculativeNumberModulus(Self::simplified(this), hint);
            }
            IrOpcode::kJSBitwiseAnd => {
                return SimplifiedOperatorBuilder::SpeculativeNumberBitwiseAnd(Self::simplified(this), hint);
            }
            IrOpcode::kJSBitwiseOr => {
                return SimplifiedOperatorBuilder::SpeculativeNumberBitwiseOr(Self::simplified(this), hint);
            }
            IrOpcode::kJSBitwiseXor => {
                return SimplifiedOperatorBuilder::SpeculativeNumberBitwiseXor(Self::simplified(this), hint);
            }
            IrOpcode::kJSShiftLeft => {
                return SimplifiedOperatorBuilder::SpeculativeNumberShiftLeft(Self::simplified(this), hint);
            }
            IrOpcode::kJSShiftRight => {
                return SimplifiedOperatorBuilder::SpeculativeNumberShiftRight(Self::simplified(this), hint);
            }
            IrOpcode::kJSShiftRightLogical => {
                return SimplifiedOperatorBuilder::SpeculativeNumberShiftRightLogical(Self::simplified(this), hint);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn SpeculativeBigIntOp(this: *mut Self, hint: BigIntOperationHint) -> *const Operator {
        match Operator::opcode((*this).op_) as IrOpcode_Value {
            IrOpcode::kJSAdd => return SimplifiedOperatorBuilder::SpeculativeBigIntAdd(Self::simplified(this), hint),
            IrOpcode::kJSSubtract => {
                return SimplifiedOperatorBuilder::SpeculativeBigIntSubtract(Self::simplified(this), hint);
            }
            IrOpcode::kJSMultiply => {
                return SimplifiedOperatorBuilder::SpeculativeBigIntMultiply(Self::simplified(this), hint);
            }
            IrOpcode::kJSDivide => {
                return SimplifiedOperatorBuilder::SpeculativeBigIntDivide(Self::simplified(this), hint);
            }
            IrOpcode::kJSModulus => {
                return SimplifiedOperatorBuilder::SpeculativeBigIntModulus(Self::simplified(this), hint);
            }
            IrOpcode::kJSBitwiseAnd => {
                return SimplifiedOperatorBuilder::SpeculativeBigIntBitwiseAnd(Self::simplified(this), hint);
            }
            IrOpcode::kJSBitwiseOr => {
                return SimplifiedOperatorBuilder::SpeculativeBigIntBitwiseOr(Self::simplified(this), hint);
            }
            IrOpcode::kJSBitwiseXor => {
                return SimplifiedOperatorBuilder::SpeculativeBigIntBitwiseXor(Self::simplified(this), hint);
            }
            IrOpcode::kJSShiftLeft => {
                return SimplifiedOperatorBuilder::SpeculativeBigIntShiftLeft(Self::simplified(this), hint);
            }
            IrOpcode::kJSShiftRight => {
                return SimplifiedOperatorBuilder::SpeculativeBigIntShiftRight(Self::simplified(this), hint);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn SpeculativeNumberCompareOp(this: *mut Self, hint: NumberOperationHint) -> *const Operator {
        match Operator::opcode((*this).op_) as IrOpcode_Value {
            IrOpcode::kJSEqual => {
                return SimplifiedOperatorBuilder::SpeculativeNumberEqual(Self::simplified(this), hint);
            }
            IrOpcode::kJSLessThan => {
                return SimplifiedOperatorBuilder::SpeculativeNumberLessThan(Self::simplified(this), hint);
            }
            IrOpcode::kJSGreaterThan => {
                __Cr_swap_T_T_41_4e003::<*mut Node>(&raw mut (*this).left_, &raw mut (*this).right_); // a > b => b < a
                return SimplifiedOperatorBuilder::SpeculativeNumberLessThan(Self::simplified(this), hint);
            }
            IrOpcode::kJSLessThanOrEqual => {
                return SimplifiedOperatorBuilder::SpeculativeNumberLessThanOrEqual(Self::simplified(this), hint);
            }
            IrOpcode::kJSGreaterThanOrEqual => {
                __Cr_swap_T_T_41_4e003::<*mut Node>(&raw mut (*this).left_, &raw mut (*this).right_); // a >= b => b <= a
                return SimplifiedOperatorBuilder::SpeculativeNumberLessThanOrEqual(Self::simplified(this), hint);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn SpeculativeBigIntCompareOp(this: *mut Self, hint: BigIntOperationHint) -> *const Operator {
        match Operator::opcode((*this).op_) as IrOpcode_Value {
            IrOpcode::kJSEqual => {
                return SimplifiedOperatorBuilder::SpeculativeBigIntEqual(Self::simplified(this), hint);
            }
            IrOpcode::kJSLessThan => {
                return SimplifiedOperatorBuilder::SpeculativeBigIntLessThan(Self::simplified(this), hint);
            }
            IrOpcode::kJSGreaterThan => {
                __Cr_swap_T_T_41_4e003::<*mut Node>(&raw mut (*this).left_, &raw mut (*this).right_);
                return SimplifiedOperatorBuilder::SpeculativeBigIntLessThan(Self::simplified(this), hint);
            }
            IrOpcode::kJSLessThanOrEqual => {
                return SimplifiedOperatorBuilder::SpeculativeBigIntLessThanOrEqual(Self::simplified(this), hint);
            }
            IrOpcode::kJSGreaterThanOrEqual => {
                __Cr_swap_T_T_41_4e003::<*mut Node>(&raw mut (*this).left_, &raw mut (*this).right_);
                return SimplifiedOperatorBuilder::SpeculativeBigIntLessThanOrEqual(Self::simplified(this), hint);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn BuildSpeculativeOperation(this: *mut Self, op: *const Operator) -> *mut Node {
        TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            op,
            (*this).left_,
            (*this).right_,
            (*this).effect_,
            (*this).control_,
        )
    }

    #[inline]
    pub unsafe fn TryBuildNumberBinop(this: *mut Self) -> *mut Node {
        let mut hint: NumberOperationHint = 0;
        if Self::GetBinaryNumberOperationHint(this, &raw mut hint) {
            let op = Self::SpeculativeNumberOp(this, hint);
            let node = Self::BuildSpeculativeOperation(this, op);
            return node;
        }
        std::ptr::null_mut::<Node>()
    }

    #[inline]
    pub unsafe fn TryBuildBigIntBinop(this: *mut Self) -> *mut Node {
        let mut hint: BigIntOperationHint = 0;
        if Self::GetBinaryBigIntOperationHint(this, &raw mut hint) {
            let op = Self::SpeculativeBigIntOp(this, hint);
            let node = Self::BuildSpeculativeOperation(this, op);
            return node;
        }
        std::ptr::null_mut::<Node>()
    }

    #[inline]
    pub unsafe fn TryBuildNumberCompare(this: *mut Self) -> *mut Node {
        let mut hint: NumberOperationHint = 0;
        if Self::GetCompareNumberOperationHint(this, &raw mut hint) {
            // Equality doesn't not perform ToNumber conversions on Oddballs.
            if hint == number_operation_hint::kNumberOrOddball
                && Operator::opcode((*this).op_) as i32 == IrOpcode::kJSEqual as i32
            {
                return std::ptr::null_mut::<Node>();
            }
            let op = Self::SpeculativeNumberCompareOp(this, hint);
            let node = Self::BuildSpeculativeOperation(this, op);
            return node;
        }
        std::ptr::null_mut::<Node>()
    }

    #[inline]
    pub unsafe fn TryBuildBigIntCompare(this: *mut Self) -> *mut Node {
        let mut hint: BigIntOperationHint = 0;
        if Self::GetCompareBigIntOperationHint(this, &raw mut hint) {
            let op = Self::SpeculativeBigIntCompareOp(this, hint);
            let node = Self::BuildSpeculativeOperation(this, op);
            return node;
        }
        std::ptr::null_mut::<Node>()
    }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { JSTypeHintLowering::jsgraph((*this).lowering_) }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified(Self::jsgraph(this))
    }

    #[inline]
    pub unsafe fn GetBinaryOperationHint(this: *mut Self) -> BinaryOperationHint {
        if (*this).slot_.IsInvalid() && !EmbeddedHintParameter::IsInvalid(&raw const (*this).embedded_hint_) {
            return *get_c176(EmbeddedHintParameter::hint(&raw const (*this).embedded_hint_));
        }
        JSTypeHintLowering::GetBinaryOperationHint((*this).lowering_, (*this).slot_)
    }

    #[inline]
    pub unsafe fn GetCompareOperationHint(this: *mut Self) -> CompareOperationHint {
        if (*this).slot_.IsInvalid() && !EmbeddedHintParameter::IsInvalid(&raw const (*this).embedded_hint_) {
            return *get_09a7(EmbeddedHintParameter::hint(&raw const (*this).embedded_hint_));
        }
        JSTypeHintLowering::GetCompareOperationHint((*this).lowering_, (*this).slot_)
    }
}

impl JSTypeHintLowering {
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        jsgraph: *mut JSGraph,
        feedback_vector: FeedbackVectorRef,
        flags: Flags<u32, u32>,
    ) {
        (*this).broker_ = broker;
        (*this).jsgraph_ = jsgraph;
        (*this).flags_ = flags;
        (*this).feedback_vector_ = feedback_vector;
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate(Self::jsgraph(this)) }

    pub unsafe fn GetBinaryOperationHint(this: *const Self, slot: FeedbackSlot) -> BinaryOperationHint {
        rt::local!(source, FeedbackSource);
        FeedbackSource::ctor(source, Self::feedback_vector(this), slot);
        JSHeapBroker::GetFeedbackForBinaryOperation(Self::broker(this), source)
    }

    pub unsafe fn GetCompareOperationHint(this: *const Self, slot: FeedbackSlot) -> CompareOperationHint {
        rt::local!(source, FeedbackSource);
        FeedbackSource::ctor(source, Self::feedback_vector(this), slot);
        JSHeapBroker::GetFeedbackForCompareOperation(Self::broker(this), source)
    }

    /// Potential reduction of unary operations (e.g. negation).
    pub unsafe fn ReduceTypeOfOperation(
        this: *const Self,
        op: *const Operator,
        operand: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        let node = Self::BuildDeoptIfFeedbackIsInsufficient(
            this,
            slot,
            effect,
            control,
            deoptimize_reason::kInsufficientTypeFeedbackForUnaryOperation,
        );
        if !node.is_null() {
            return JSTypeHintLowering_LoweringResult::Exit(node);
        }
        rt::local!(feedback, FeedbackSource);
        FeedbackSource::ctor(feedback, Self::feedback_vector(this), slot);
        let hint = JSHeapBroker::GetFeedbackForTypeOf(Self::broker(this), feedback);
        match hint {
            TypeOfFeedback::kNumber | TypeOfFeedback::kSmi => {
                let check = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    SimplifiedOperatorBuilder::CheckNumber(
                        JSGraph::simplified(Self::jsgraph(this)),
                        &FeedbackSource::new(),
                    ),
                    operand,
                    effect,
                    control,
                );
                let node = JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    JSHeapBroker::number_string(Self::broker(this)).base.base.base.base,
                    Self::broker(this),
                );
                return JSTypeHintLowering_LoweringResult::SideEffectFree(node, check, control);
            }
            TypeOfFeedback::kString => {
                let check = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    SimplifiedOperatorBuilder::CheckString(
                        JSGraph::simplified(Self::jsgraph(this)),
                        &FeedbackSource::new(),
                    ),
                    operand,
                    effect,
                    control,
                );
                let node = JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    JSHeapBroker::string_string(Self::broker(this)).base.base.base.base,
                    Self::broker(this),
                );
                return JSTypeHintLowering_LoweringResult::SideEffectFree(node, check, control);
            }
            TypeOfFeedback::kFunction => {
                let condition = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    SimplifiedOperatorBuilder::ObjectIsDetectableCallable(JSGraph::simplified(Self::jsgraph(this))),
                    operand,
                );
                let check = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    SimplifiedOperatorBuilder::CheckIf(
                        JSGraph::simplified(Self::jsgraph(this)),
                        deoptimize_reason::kNotDetectableReceiver,
                        &FeedbackSource::new(),
                    ),
                    condition,
                    effect,
                    control,
                );
                let node = JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    JSHeapBroker::function_string(Self::broker(this)).base.base.base.base,
                    Self::broker(this),
                );
                return JSTypeHintLowering_LoweringResult::SideEffectFree(node, check, control);
            }
            _ => {}
        }
        JSTypeHintLowering_LoweringResult::NoChange()
    }

    pub unsafe fn ReduceUnaryOperationWithEmbeddedHint(
        this: *const Self,
        op: *const Operator,
        operand: *mut Node,
        effect: *mut Node,
        control: *mut Node,
    ) -> JSTypeHintLowering_LoweringResult {
        let embedded_hint = *EmbeddedHintParameterOf(op);
        let node = Self::BuildDeoptIfFeedbackIsInsufficient_EmbeddedHintParameter_ref(
            this,
            &raw const embedded_hint,
            effect,
            control,
            deoptimize_reason::kInsufficientTypeFeedbackForUnaryOperation,
        );
        if !node.is_null() {
            return JSTypeHintLowering_LoweringResult::Exit(node);
        }
        let hint = *get_c176(EmbeddedHintParameter::hint(&raw const embedded_hint));
        match Operator::opcode(op) as IrOpcode_Value {
            IrOpcode::kJSBitwiseNot => {
                // Lower to a speculative xor with -1 if we have some kind of Number
                // feedback.
                let mut b = JSSpeculativeBinopBuilder::new_EmbeddedHintParameter_ref(
                    this,
                    JSOperatorBuilder::BitwiseXor_BinaryOperationHint(JSGraph::javascript(Self::jsgraph(this)), hint),
                    operand,
                    JSGraph::SmiConstant(Self::jsgraph(this), -1),
                    effect,
                    control,
                    embedded_hint,
                );
                let node = JSSpeculativeBinopBuilder::TryBuildNumberBinop(&raw mut b);
                if !node.is_null() {
                    return JSTypeHintLowering_LoweringResult::SideEffectFree(node, node, control);
                }
            }
            IrOpcode::kJSDecrement => {
                // Lower to a speculative subtraction of 1 if we have some kind of Number
                // feedback.
                let mut b = JSSpeculativeBinopBuilder::new_EmbeddedHintParameter_ref(
                    this,
                    JSOperatorBuilder::Subtract_BinaryOperationHint(JSGraph::javascript(Self::jsgraph(this)), hint),
                    operand,
                    JSGraph::SmiConstant(Self::jsgraph(this), 1),
                    effect,
                    control,
                    embedded_hint,
                );
                let node = JSSpeculativeBinopBuilder::TryBuildNumberBinop(&raw mut b);
                if !node.is_null() {
                    return JSTypeHintLowering_LoweringResult::SideEffectFree(node, node, control);
                }
            }
            IrOpcode::kJSIncrement => {
                // Lower to a speculative addition of 1 if we have some kind of Number
                // feedback.
                let mut b = JSSpeculativeBinopBuilder::new_EmbeddedHintParameter_ref(
                    this,
                    JSOperatorBuilder::Add_BinaryOperationHint(JSGraph::javascript(Self::jsgraph(this)), hint),
                    operand,
                    JSGraph::SmiConstant(Self::jsgraph(this), 1),
                    effect,
                    control,
                    embedded_hint,
                );
                let node = JSSpeculativeBinopBuilder::TryBuildNumberBinop(&raw mut b);
                if !node.is_null() {
                    return JSTypeHintLowering_LoweringResult::SideEffectFree(node, node, control);
                }
            }
            IrOpcode::kJSNegate => {
                // Lower to a speculative multiplication with -1 if we have some kind of
                // Number feedback.
                let mut b = JSSpeculativeBinopBuilder::new_EmbeddedHintParameter_ref(
                    this,
                    JSOperatorBuilder::Multiply_BinaryOperationHint(JSGraph::javascript(Self::jsgraph(this)), hint),
                    operand,
                    JSGraph::SmiConstant(Self::jsgraph(this), -1),
                    effect,
                    control,
                    embedded_hint,
                );
                let node = JSSpeculativeBinopBuilder::TryBuildNumberBinop(&raw mut b);
                if !node.is_null() {
                    return JSTypeHintLowering_LoweringResult::SideEffectFree(node, node, control);
                }
                if MachineOperatorBuilder::Is64(MachineGraph::machine(Self::jsgraph(this) as *const MachineGraph))
                    && hint == binary_operation_hint::kBigInt
                {
                    let node = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                        SimplifiedOperatorBuilder::SpeculativeBigIntNegate(
                            JSGraph::simplified(Self::jsgraph(this)),
                            big_int_operation_hint::kBigInt,
                        ),
                        operand,
                        effect,
                        control,
                    );
                    return JSTypeHintLowering_LoweringResult::SideEffectFree(node, node, control);
                }
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        JSTypeHintLowering_LoweringResult::NoChange()
    }

    /// Potential reduction of binary (arithmetic, logical, shift and relational
    /// comparison) operations.
    pub unsafe fn ReduceBinaryOperation(
        this: *const Self,
        op: *const Operator,
        left: *mut Node,
        right: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        match Operator::opcode(op) as IrOpcode_Value {
            IrOpcode::kJSInstanceOf => {
                let node = Self::BuildDeoptIfFeedbackIsInsufficient(
                    this,
                    slot,
                    effect,
                    control,
                    deoptimize_reason::kInsufficientTypeFeedbackForCompareOperation,
                );
                if !node.is_null() {
                    return JSTypeHintLowering_LoweringResult::Exit(node);
                }
                // TODO(turbofan): Should we generally support early lowering of
                // JSInstanceOf operators here?
            }
            IrOpcode::kJSBitwiseOr
            | IrOpcode::kJSBitwiseXor
            | IrOpcode::kJSBitwiseAnd
            | IrOpcode::kJSShiftLeft
            | IrOpcode::kJSShiftRight
            | IrOpcode::kJSShiftRightLogical
            | IrOpcode::kJSAdd
            | IrOpcode::kJSSubtract
            | IrOpcode::kJSMultiply
            | IrOpcode::kJSDivide
            | IrOpcode::kJSModulus
            | IrOpcode::kJSExponentiate => {
                let node = Self::BuildDeoptIfFeedbackIsInsufficient(
                    this,
                    slot,
                    effect,
                    control,
                    deoptimize_reason::kInsufficientTypeFeedbackForBinaryOperation,
                );
                if !node.is_null() {
                    return JSTypeHintLowering_LoweringResult::Exit(node);
                }
                let mut b = JSSpeculativeBinopBuilder::new(this, op, left, right, effect, control, slot);
                let node = JSSpeculativeBinopBuilder::TryBuildNumberBinop(&raw mut b);
                if !node.is_null() {
                    return JSTypeHintLowering_LoweringResult::SideEffectFree(node, node, control);
                }
                if Operator::opcode(op) as i32 != IrOpcode::kJSShiftRightLogical as i32
                    && Operator::opcode(op) as i32 != IrOpcode::kJSExponentiate as i32
                {
                    let node = JSSpeculativeBinopBuilder::TryBuildBigIntBinop(&raw mut b);
                    if !node.is_null() {
                        return JSTypeHintLowering_LoweringResult::SideEffectFree(node, node, control);
                    }
                }
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        JSTypeHintLowering_LoweringResult::NoChange()
    }

    pub unsafe fn ReduceBinaryOperationWithEmbeddedHint(
        this: *const Self,
        op: *const Operator,
        left: *mut Node,
        right: *mut Node,
        effect: *mut Node,
        control: *mut Node,
    ) -> JSTypeHintLowering_LoweringResult {
        match Operator::opcode(op) as IrOpcode_Value {
            IrOpcode::kJSEqual
            | IrOpcode::kJSLessThan
            | IrOpcode::kJSGreaterThan
            | IrOpcode::kJSLessThanOrEqual
            | IrOpcode::kJSGreaterThanOrEqual => {
                let embedded_hint = *EmbeddedHintParameterOf(op);
                let node = Self::BuildDeoptIfFeedbackIsInsufficient_EmbeddedHintParameter_ref(
                    this,
                    &raw const embedded_hint,
                    effect,
                    control,
                    deoptimize_reason::kInsufficientTypeFeedbackForCompareOperation,
                );
                if !node.is_null() {
                    return JSTypeHintLowering_LoweringResult::Exit(node);
                }
                let mut b = JSSpeculativeBinopBuilder::new_EmbeddedHintParameter_ref(
                    this,
                    op,
                    left,
                    right,
                    effect,
                    control,
                    embedded_hint,
                );
                let node = JSSpeculativeBinopBuilder::TryBuildNumberCompare(&raw mut b);
                if !node.is_null() {
                    return JSTypeHintLowering_LoweringResult::SideEffectFree(node, node, control);
                }
                let node = JSSpeculativeBinopBuilder::TryBuildBigIntCompare(&raw mut b);
                if !node.is_null() {
                    return JSTypeHintLowering_LoweringResult::SideEffectFree(node, node, control);
                }
            }
            IrOpcode::kJSStrictEqual => {
                let node = Self::BuildDeoptIfFeedbackIsInsufficient_EmbeddedHintParameter_ref(
                    this,
                    EmbeddedHintParameterOf(op),
                    effect,
                    control,
                    deoptimize_reason::kInsufficientTypeFeedbackForCompareOperation,
                );
                if !node.is_null() {
                    return JSTypeHintLowering_LoweringResult::Exit(node);
                }
            }
            IrOpcode::kJSBitwiseOr
            | IrOpcode::kJSBitwiseXor
            | IrOpcode::kJSBitwiseAnd
            | IrOpcode::kJSShiftLeft
            | IrOpcode::kJSShiftRight
            | IrOpcode::kJSShiftRightLogical
            | IrOpcode::kJSAdd
            | IrOpcode::kJSSubtract
            | IrOpcode::kJSMultiply
            | IrOpcode::kJSDivide
            | IrOpcode::kJSModulus
            | IrOpcode::kJSExponentiate => {
                let embedded_hint = *EmbeddedHintParameterOf(op);
                let node = Self::BuildDeoptIfFeedbackIsInsufficient_EmbeddedHintParameter_ref(
                    this,
                    &raw const embedded_hint,
                    effect,
                    control,
                    deoptimize_reason::kInsufficientTypeFeedbackForBinaryOperation,
                );
                if !node.is_null() {
                    return JSTypeHintLowering_LoweringResult::Exit(node);
                }
                let mut b = JSSpeculativeBinopBuilder::new_EmbeddedHintParameter_ref(
                    this,
                    op,
                    left,
                    right,
                    effect,
                    control,
                    embedded_hint,
                );
                let node = JSSpeculativeBinopBuilder::TryBuildNumberBinop(&raw mut b);
                if !node.is_null() {
                    return JSTypeHintLowering_LoweringResult::SideEffectFree(node, node, control);
                }
                if Operator::opcode(op) as i32 != IrOpcode::kJSShiftRightLogical as i32
                    && Operator::opcode(op) as i32 != IrOpcode::kJSExponentiate as i32
                {
                    let node = JSSpeculativeBinopBuilder::TryBuildBigIntBinop(&raw mut b);
                    if !node.is_null() {
                        return JSTypeHintLowering_LoweringResult::SideEffectFree(node, node, control);
                    }
                }
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        JSTypeHintLowering_LoweringResult::NoChange()
    }

    /// Potential reduction to for..in operations
    pub unsafe fn ReduceForInNextOperation(
        this: *const Self,
        receiver: *mut Node,
        cache_array: *mut Node,
        cache_type: *mut Node,
        index: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        let node = Self::BuildDeoptIfFeedbackIsInsufficient(
            this,
            slot,
            effect,
            control,
            deoptimize_reason::kInsufficientTypeFeedbackForForIn,
        );
        if !node.is_null() {
            return JSTypeHintLowering_LoweringResult::Exit(node);
        }
        JSTypeHintLowering_LoweringResult::NoChange()
    }

    pub unsafe fn ReduceForInPrepareOperation(
        this: *const Self,
        enumerator: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        let node = Self::BuildDeoptIfFeedbackIsInsufficient(
            this,
            slot,
            effect,
            control,
            deoptimize_reason::kInsufficientTypeFeedbackForForIn,
        );
        if !node.is_null() {
            return JSTypeHintLowering_LoweringResult::Exit(node);
        }
        JSTypeHintLowering_LoweringResult::NoChange()
    }

    /// Potential reduction to ToNumber operations
    pub unsafe fn ReduceToNumberOperation(
        this: *const Self,
        input: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        let mut hint: NumberOperationHint = 0;
        if BinaryOperationHintToNumberOperationHint(Self::GetBinaryOperationHint(this, slot), &raw mut hint) {
            let node = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                SimplifiedOperatorBuilder::SpeculativeToNumber(
                    JSGraph::simplified(Self::jsgraph(this)),
                    hint,
                    &FeedbackSource::new(),
                ),
                input,
                effect,
                control,
            );
            return JSTypeHintLowering_LoweringResult::SideEffectFree(node, node, control);
        }
        JSTypeHintLowering_LoweringResult::NoChange()
    }

    /// Potential reduction of construct operations.
    pub unsafe fn ReduceConstructOperation(
        this: *const Self,
        op: *const Operator,
        args: *const *mut Node,
        arg_count: i32,
        effect: *mut Node,
        control: *mut Node,
        slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        let node = Self::BuildDeoptIfFeedbackIsInsufficient(
            this,
            slot,
            effect,
            control,
            deoptimize_reason::kInsufficientTypeFeedbackForConstruct,
        );
        if !node.is_null() {
            return JSTypeHintLowering_LoweringResult::Exit(node);
        }
        JSTypeHintLowering_LoweringResult::NoChange()
    }

    /// Potential reduction of property access and call operations.
    pub unsafe fn ReduceGetIteratorOperation(
        this: *const Self,
        op: *const Operator,
        receiver: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        load_slot: FeedbackSlot,
        call_slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        let node = Self::BuildDeoptIfFeedbackIsInsufficient(
            this,
            load_slot,
            effect,
            control,
            deoptimize_reason::kInsufficientTypeFeedbackForGenericNamedAccess,
        );
        if !node.is_null() {
            return JSTypeHintLowering_LoweringResult::Exit(node);
        }
        JSTypeHintLowering_LoweringResult::NoChange()
    }

    /// Potential reduction of property access operations.
    pub unsafe fn ReduceLoadNamedOperation(
        this: *const Self,
        op: *const Operator,
        effect: *mut Node,
        control: *mut Node,
        slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        let node = Self::BuildDeoptIfFeedbackIsInsufficient(
            this,
            slot,
            effect,
            control,
            deoptimize_reason::kInsufficientTypeFeedbackForGenericNamedAccess,
        );
        if !node.is_null() {
            return JSTypeHintLowering_LoweringResult::Exit(node);
        }
        JSTypeHintLowering_LoweringResult::NoChange()
    }

    pub unsafe fn ReduceLoadKeyedOperation(
        this: *const Self,
        op: *const Operator,
        obj: *mut Node,
        key: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        let node = Self::BuildDeoptIfFeedbackIsInsufficient(
            this,
            slot,
            effect,
            control,
            deoptimize_reason::kInsufficientTypeFeedbackForGenericKeyedAccess,
        );
        if !node.is_null() {
            return JSTypeHintLowering_LoweringResult::Exit(node);
        }
        JSTypeHintLowering_LoweringResult::NoChange()
    }

    pub unsafe fn ReduceStoreNamedOperation(
        this: *const Self,
        op: *const Operator,
        obj: *mut Node,
        val: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        let node = Self::BuildDeoptIfFeedbackIsInsufficient(
            this,
            slot,
            effect,
            control,
            deoptimize_reason::kInsufficientTypeFeedbackForGenericNamedAccess,
        );
        if !node.is_null() {
            return JSTypeHintLowering_LoweringResult::Exit(node);
        }
        JSTypeHintLowering_LoweringResult::NoChange()
    }

    pub unsafe fn ReduceStoreKeyedOperation(
        this: *const Self,
        op: *const Operator,
        obj: *mut Node,
        key: *mut Node,
        val: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        let node = Self::BuildDeoptIfFeedbackIsInsufficient(
            this,
            slot,
            effect,
            control,
            deoptimize_reason::kInsufficientTypeFeedbackForGenericKeyedAccess,
        );
        if !node.is_null() {
            return JSTypeHintLowering_LoweringResult::Exit(node);
        }
        JSTypeHintLowering_LoweringResult::NoChange()
    }

    pub unsafe fn BuildDeoptIfFeedbackIsInsufficient(
        this: *const Self,
        slot: FeedbackSlot,
        effect: *mut Node,
        control: *mut Node,
        reason: DeoptimizeReason,
    ) -> *mut Node {
        if base_op_and_T_T_26ac5(Self::flags(this), Self::kBailoutOnUninitialized).base_op_lnot_const_bdfd3() {
            return std::ptr::null_mut::<Node>();
        }
        rt::local!(source, FeedbackSource);
        FeedbackSource::ctor(source, Self::feedback_vector(this), slot);
        if !JSHeapBroker::FeedbackIsInsufficient(Self::broker(this), source) {
            return std::ptr::null_mut::<Node>();
        }
        let deoptimize = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            CommonOperatorBuilder::Deoptimize(
                MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                reason,
                &FeedbackSource::new(),
            ),
            MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph),
            effect,
            control,
        );
        let frame_state = NodeProperties::FindFrameStateBefore(
            deoptimize,
            MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph),
        );
        Node::ReplaceInput(deoptimize, 0, frame_state);
        deoptimize
    }

    pub unsafe fn BuildDeoptIfFeedbackIsInsufficient_EmbeddedHintParameter_ref(
        this: *const Self,
        embedded_hint: *const EmbeddedHintParameter,
        effect: *mut Node,
        control: *mut Node,
        reason: DeoptimizeReason,
    ) -> *mut Node {
        if base_op_and_T_T_26ac5(Self::flags(this), Self::kBailoutOnUninitialized).base_op_lnot_const_bdfd3() {
            return std::ptr::null_mut::<Node>();
        }
        let feedback_is_sufficient = visit_Lambda_be21(
            &mut JSTypeHintLowering_BuildDeoptIfFeedbackIsInsufficient_Lambda { _empty: 0 },
            EmbeddedHintParameter::hint(embedded_hint),
        );
        if feedback_is_sufficient {
            return std::ptr::null_mut::<Node>();
        }
        let deoptimize = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            CommonOperatorBuilder::Deoptimize(
                MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                reason,
                &FeedbackSource::new(),
            ),
            MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph),
            effect,
            control,
        );
        let frame_state = NodeProperties::FindFrameStateBefore(
            deoptimize,
            MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph),
        );
        Node::ReplaceInput(deoptimize, 0, frame_state);
        deoptimize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypeHintLowering_BuildDeoptIfFeedbackIsInsufficient_Lambda {
    pub _empty: u8,
}

impl JSTypeHintLowering_BuildDeoptIfFeedbackIsInsufficient_Lambda {
    #[inline]
    pub unsafe fn call_monostate(this: *const Self, h: monostate) -> bool { false }

    #[inline]
    pub unsafe fn call<const N: u8>(this: *const Self, h: u8) -> bool { h != N }
}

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
    pub broker_: *mut JSHeapBroker,
    pub jsgraph_: *mut JSGraph,
    pub flags_: Flags<u32, u32>,
    pub feedback_vector_: FeedbackVectorRef,
}

/// Flags that control the mode of operation.
pub type JSTypeHintLowering_Flag = u32;
impl JSTypeHintLowering {
    pub const kNoFlags: JSTypeHintLowering_Flag = 0;
    pub const kBailoutOnUninitialized: JSTypeHintLowering_Flag = 1 << 1;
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
pub struct JSTypeHintLowering_LoweringResult {
    pub kind_: JSTypeHintLowering_LoweringResult_LoweringResultKind,
    pub value_: *mut Node,
    pub effect_: *mut Node,
    pub control_: *mut Node,
}

impl JSTypeHintLowering_LoweringResult {
    #[inline]
    pub unsafe fn value(this: *const Self) -> *mut Node { (*this).value_ }

    #[inline]
    pub unsafe fn effect(this: *const Self) -> *mut Node { (*this).effect_ }

    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut Node { (*this).control_ }

    #[inline]
    pub unsafe fn IsExit(this: *const Self) -> bool {
        (*this).kind_ == js_type_hint_lowering_lowering_result_lowering_result_kind::kExit
    }

    #[inline]
    pub unsafe fn IsSideEffectFree(this: *const Self) -> bool {
        (*this).kind_ == js_type_hint_lowering_lowering_result_lowering_result_kind::kSideEffectFree
    }

    #[inline]
    pub unsafe fn SideEffectFree(value: *mut Node, effect: *mut Node, control: *mut Node) -> Self {
        Self::new(js_type_hint_lowering_lowering_result_lowering_result_kind::kSideEffectFree, value, effect, control)
    }

    #[inline]
    pub unsafe fn NoChange() -> Self {
        Self::new(
            js_type_hint_lowering_lowering_result_lowering_result_kind::kNoChange,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        )
    }

    #[inline]
    pub unsafe fn Exit(control: *mut Node) -> Self {
        Self::new(
            js_type_hint_lowering_lowering_result_lowering_result_kind::kExit,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
            control,
        )
    }
}

pub type JSTypeHintLowering_LoweringResult_LoweringResultKind = i32;
pub mod js_type_hint_lowering_lowering_result_lowering_result_kind {
    pub const kNoChange: i32 = 0;
    pub const kSideEffectFree: i32 = 1;
    pub const kExit: i32 = 2;
}

impl JSTypeHintLowering_LoweringResult {
    #[inline]
    pub unsafe fn new(
        kind: JSTypeHintLowering_LoweringResult_LoweringResultKind,
        value: *mut Node,
        effect: *mut Node,
        control: *mut Node,
    ) -> Self {
        Self { kind_: kind, value_: value, effect_: effect, control_: control }
    }
}

impl JSTypeHintLowering {
    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_ }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags<u32, u32> { (*this).flags_ }

    #[inline]
    pub unsafe fn feedback_vector(this: *const Self) -> FeedbackVectorRef { (*this).feedback_vector_ }
}
