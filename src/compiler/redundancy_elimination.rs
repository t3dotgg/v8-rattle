// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/redundancy-elimination.cc, src/compiler/redundancy-elimination.h

use crate::src::compiler::common_operator::TypeGuardTypeOf;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{
    CheckBoundsParameters, CheckBoundsParametersOf, CheckMinusZeroParameters, CheckMinusZeroParametersOf,
    CheckTaggedInputParameters, CheckTaggedInputParametersOf, NumberOperationHintOf, check_bounds_flag,
    number_operation_hint,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::base::flags::op_and_CheckBoundsFlags_ref_CheckBoundsFlag;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector_const_EffectPathChecks_ptr;

impl RedundancyElimination {
    pub unsafe fn ctor(this: *mut Self, editor: *mut AdvancedReducer_Editor, jsgraph: *mut JSGraph, zone: *mut Zone) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const RedundancyElimination_VTABLE.0.0.slots as *const rt::Table;
        (*this).node_checks_ = RedundancyElimination_PathChecksForEffectNodes::new(zone);
        (*this).jsgraph_ = jsgraph;
        (*this).zone_ = zone;
    }

    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if !RedundancyElimination_PathChecksForEffectNodes::Get(&raw const (*this).node_checks_, node).is_null() {
            return Reducer::NoChange();
        }
        match Node::opcode(node) {
            IrOpcode::kCheckBigInt
            | IrOpcode::kCheckedBigIntToBigInt64
            | IrOpcode::kCheckBounds
            | IrOpcode::kCheckClosure
            | IrOpcode::kCheckEqualsInternalizedString
            | IrOpcode::kCheckEqualsSymbol
            | IrOpcode::kCheckFloat64Hole
            | IrOpcode::kCheckHeapObject
            | IrOpcode::kCheckIf
            | IrOpcode::kCheckInternalizedString
            | IrOpcode::kCheckNotTaggedHole
            | IrOpcode::kCheckNumber
            | IrOpcode::kCheckNumberFitsInt32
            | IrOpcode::kCheckReceiver
            | IrOpcode::kCheckReceiverOrNullOrUndefined
            | IrOpcode::kCheckSmi
            | IrOpcode::kCheckString
            | IrOpcode::kCheckStringOrStringWrapper
            | IrOpcode::kCheckSymbol
            | IrOpcode::kTypeGuard
            | IrOpcode::kStringCharCodeAt
            | IrOpcode::kStringCodePointAt
            | IrOpcode::kStringFromCodePointAt
            | IrOpcode::kStringSubstring
            | IrOpcode::kCheckedInt32Add
            | IrOpcode::kCheckedInt32Sub
            | IrOpcode::kCheckedInt32Div
            | IrOpcode::kCheckedInt32Mod
            | IrOpcode::kCheckedUint32Div
            | IrOpcode::kCheckedUint32Mod
            | IrOpcode::kCheckedInt32Mul
            | IrOpcode::kCheckedInt64Add
            | IrOpcode::kCheckedAdditiveSafeIntegerAdd
            | IrOpcode::kCheckedAdditiveSafeIntegerSub
            | IrOpcode::kCheckedInt64Sub
            | IrOpcode::kCheckedInt64Mul
            | IrOpcode::kCheckedInt64Div
            | IrOpcode::kCheckedInt64Mod
            | IrOpcode::kCheckedInt32ToTaggedSigned
            | IrOpcode::kCheckedInt64ToInt32
            | IrOpcode::kCheckedInt64ToAdditiveSafeInteger
            | IrOpcode::kCheckedInt64ToTaggedSigned
            | IrOpcode::kCheckedUint32Bounds
            | IrOpcode::kCheckedUint32ToInt32
            | IrOpcode::kCheckedUint32ToTaggedSigned
            | IrOpcode::kCheckedUint64Bounds
            | IrOpcode::kCheckedUint64ToInt32
            | IrOpcode::kCheckedUint64ToInt64
            | IrOpcode::kCheckedUint64ToTaggedSigned
            | IrOpcode::kCheckedFloat64ToInt32
            | IrOpcode::kCheckedFloat64ToInt64
            | IrOpcode::kCheckedInt32ToUint64
            | IrOpcode::kCheckedInt64ToUint64
            | IrOpcode::kCheckedFloat64ToUint64
            | IrOpcode::kCheckedFloat64ToAdditiveSafeInteger
            | IrOpcode::kCheckedTaggedSignedToInt32
            | IrOpcode::kCheckedTaggedToInt32
            | IrOpcode::kCheckedTaggedToArrayIndex
            | IrOpcode::kCheckedTruncateTaggedToWord32
            | IrOpcode::kCheckedTaggedToFloat64
            | IrOpcode::kCheckedTaggedToAdditiveSafeInteger
            | IrOpcode::kCheckedTaggedToInt64
            | IrOpcode::kCheckedTaggedToUint64
            | IrOpcode::kCheckedTaggedToTaggedSigned
            | IrOpcode::kCheckedTaggedToTaggedPointer
            | IrOpcode::kBigIntAdd
            | IrOpcode::kBigIntSubtract
            | IrOpcode::kBigIntMultiply
            | IrOpcode::kBigIntDivide
            | IrOpcode::kBigIntModulus
            | IrOpcode::kBigIntBitwiseAnd
            | IrOpcode::kBigIntBitwiseOr
            | IrOpcode::kBigIntBitwiseXor
            | IrOpcode::kBigIntShiftLeft
            | IrOpcode::kBigIntShiftRight => return Self::ReduceCheckNode(this, node),
            IrOpcode::kSpeculativeNumberEqual
            | IrOpcode::kSpeculativeNumberLessThan
            | IrOpcode::kSpeculativeNumberLessThanOrEqual => {
                return Self::ReduceSpeculativeNumberComparison(this, node);
            }
            IrOpcode::kSpeculativeNumberAdd
            | IrOpcode::kSpeculativeNumberSubtract
            | IrOpcode::kSpeculativeAdditiveSafeIntegerAdd
            | IrOpcode::kSpeculativeAdditiveSafeIntegerSubtract
            | IrOpcode::kSpeculativeSmallIntegerAdd
            | IrOpcode::kSpeculativeSmallIntegerSubtract
            | IrOpcode::kSpeculativeToNumber => return Self::ReduceSpeculativeNumberOperation(this, node),
            IrOpcode::kEffectPhi => return Self::ReduceEffectPhi(this, node),
            IrOpcode::kDead => {}
            IrOpcode::kStart => return Self::ReduceStart(this, node),
            _ => return Self::ReduceOtherNode(this, node),
        }
        Reducer::NoChange()
    }
}

impl RedundancyElimination_EffectPathChecks {
    // static
    pub unsafe fn Copy_(zone: *mut Zone, checks: *const Self) -> *mut Self {
        Zone::New_EffectPathChecks_dd58(zone, checks)
    }

    // static
    pub unsafe fn Empty(zone: *mut Zone) -> *const Self {
        Zone::New_EffectPathChecks_mutrtcvoid_i32(zone, &mut std::ptr::null_mut::<rt::c_void>(), &mut 0)
    }

    pub unsafe fn Equals(this: *const Self, that: *const Self) -> bool {
        if (*this).size_ != (*that).size_ {
            return false;
        }
        let mut this_head = (*this).head_;
        let mut that_head = (*that).head_;
        while this_head != that_head {
            if (*this_head).node != (*that_head).node {
                return false;
            }
            this_head = (*this_head).next;
            that_head = (*that_head).next;
        }
        true
    }

    pub unsafe fn Merge(this: *mut Self, that: *const Self) {
        // First, we throw away the prefix of the longer list, so that
        // we have lists of the same length.
        let mut that_head = (*that).head_;
        let mut that_size = (*that).size_;
        while that_size > (*this).size_ {
            that_head = (*that_head).next;
            that_size = that_size.wrapping_sub(1);
        }
        while (*this).size_ > that_size {
            (*this).head_ = (*(*this).head_).next;
            (*this).size_ = (*this).size_.wrapping_sub(1);
        }
        // Then we go through both lists in lock-step until we find
        // the common tail.
        while (*this).head_ != that_head {
            (*this).size_ = (*this).size_.wrapping_sub(1);
            (*this).head_ = (*(*this).head_).next;
            that_head = (*that_head).next;
        }
    }

    pub unsafe fn AddCheck(this: *const Self, zone: *mut Zone, mut node: *mut Node) -> *const Self {
        let mut head = Zone::New_Check_Node_ptr_ref_Check_ptr_ref(zone, &raw mut node, &raw const (*this).head_);
        Zone::New_EffectPathChecks_f894(zone, &raw mut head, &mut (*this).size_.wrapping_add(1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Subsumption {
    pub kind_: Subsumption_Kind,
    pub conversion_op_: *const Operator,
}

pub type Subsumption_Kind = i32;
pub mod subsumption_kind {
    pub const kNone: i32 = 0;
    pub const kImplicit: i32 = 1;
    pub const kWithConversion: i32 = 2;
}

impl Subsumption {
    #[inline]
    pub unsafe fn None_() -> Self { Self::new(subsumption_kind::kNone, std::ptr::null::<Operator>()) }

    #[inline]
    pub unsafe fn Implicit() -> Self { Self::new(subsumption_kind::kImplicit, std::ptr::null::<Operator>()) }

    #[inline]
    pub unsafe fn WithConversion(conversion_op: *const Operator) -> Self {
        Self::new(subsumption_kind::kWithConversion, conversion_op)
    }

    #[inline]
    pub unsafe fn IsNone(self) -> bool { self.kind_ == subsumption_kind::kNone }

    #[inline]
    pub unsafe fn IsWithConversion(self) -> bool { self.kind_ == subsumption_kind::kWithConversion }

    #[inline]
    pub unsafe fn conversion_operator(self) -> *const Operator { self.conversion_op_ }

    #[inline]
    pub unsafe fn new(kind: Subsumption_Kind, conversion_op: *const Operator) -> Self {
        Self { kind_: kind, conversion_op_: conversion_op }
    }
}

// Does check {a} subsume check {b}?
pub unsafe fn CheckSubsumes(a: *const Node, b: *const Node, machine: *mut MachineOperatorBuilder) -> Subsumption {
    let mut subsumption = Subsumption::Implicit();
    if Node::op(a) != Node::op(b) {
        if !(Node::opcode(a) as i32 == IrOpcode::kCheckInternalizedString as i32
            && Node::opcode(b) as i32 == IrOpcode::kCheckString as i32)
        {
            if !(Node::opcode(a) as i32 == IrOpcode::kCheckString as i32
                && Node::opcode(b) as i32 == IrOpcode::kCheckStringOrStringWrapper as i32)
            {
                if !(Node::opcode(a) as i32 == IrOpcode::kCheckInternalizedString as i32
                    && Node::opcode(b) as i32 == IrOpcode::kCheckStringOrStringWrapper as i32)
                {
                    if !(Node::opcode(a) as i32 == IrOpcode::kCheckSmi as i32
                        && Node::opcode(b) as i32 == IrOpcode::kCheckNumber as i32)
                    {
                        if !(Node::opcode(a) as i32 == IrOpcode::kCheckSmi as i32
                            && Node::opcode(b) as i32 == IrOpcode::kCheckNumberFitsInt32 as i32)
                        {
                            if !(Node::opcode(a) as i32 == IrOpcode::kCheckNumberFitsInt32 as i32
                                && Node::opcode(b) as i32 == IrOpcode::kCheckNumber as i32)
                            {
                                if !(Node::opcode(a) as i32 == IrOpcode::kCheckedTaggedSignedToInt32 as i32
                                    && Node::opcode(b) as i32 == IrOpcode::kCheckedTaggedToInt32 as i32)
                                {
                                    if Node::opcode(a) as i32 == IrOpcode::kCheckedTaggedSignedToInt32 as i32
                                        && Node::opcode(b) as i32 == IrOpcode::kCheckedTaggedToArrayIndex as i32
                                    {
                                        // CheckedTaggedSignedToInt32(node) implies
                                        // CheckedTaggedToArrayIndex(node)
                                        if MachineOperatorBuilder::Is64(machine) {
                                            // On 64 bit architectures, ArrayIndex is 64 bit.
                                            subsumption = Subsumption::WithConversion(
                                                MachineOperatorBuilder::ChangeInt32ToInt64(machine),
                                            );
                                        }
                                    } else if Node::opcode(a) as i32 == IrOpcode::kCheckedTaggedToInt32 as i32
                                        && Node::opcode(b) as i32 == IrOpcode::kCheckedTaggedToArrayIndex as i32
                                    {
                                        // CheckedTaggedToInt32(node) implies CheckedTaggedToArrayIndex(node)
                                        if MachineOperatorBuilder::Is64(machine) {
                                            // On 64 bit architectures, ArrayIndex is 64 bit.
                                            subsumption = Subsumption::WithConversion(
                                                MachineOperatorBuilder::ChangeInt32ToInt64(machine),
                                            );
                                        }
                                    } else if !(Node::opcode(a) as i32 == IrOpcode::kCheckReceiver as i32
                                        && Node::opcode(b) as i32 == IrOpcode::kCheckReceiverOrNullOrUndefined as i32)
                                    {
                                        if Node::opcode(a) as i32 != Node::opcode(b) as i32 {
                                            return Subsumption::None_();
                                        } else {
                                            match Node::opcode(a) {
                                                IrOpcode::kCheckBounds
                                                | IrOpcode::kCheckSmi
                                                | IrOpcode::kCheckString
                                                | IrOpcode::kCheckStringOrStringWrapper
                                                | IrOpcode::kCheckNumber
                                                | IrOpcode::kCheckNumberFitsInt32
                                                | IrOpcode::kCheckBigInt
                                                | IrOpcode::kCheckedBigIntToBigInt64 => {}
                                                IrOpcode::kTypeGuard => {
                                                    let at = TypeGuardTypeOf(Node::op(a));
                                                    let bt = TypeGuardTypeOf(Node::op(b));
                                                    // {a}.type has to be narrower than (or equal to) {b}.type for
                                                    // {b}.type to be a redundant check.
                                                    if !Type::Is(&raw const at, bt) {
                                                        return Subsumption::None_();
                                                    }
                                                }
                                                IrOpcode::kCheckedInt32ToTaggedSigned
                                                | IrOpcode::kCheckedInt32ToUint64
                                                | IrOpcode::kCheckedInt64ToUint64
                                                | IrOpcode::kCheckedInt64ToInt32
                                                | IrOpcode::kCheckedInt64ToAdditiveSafeInteger
                                                | IrOpcode::kCheckedInt64ToTaggedSigned
                                                | IrOpcode::kCheckedTaggedSignedToInt32
                                                | IrOpcode::kCheckedTaggedToTaggedPointer
                                                | IrOpcode::kCheckedTaggedToTaggedSigned
                                                | IrOpcode::kCheckedTaggedToArrayIndex
                                                | IrOpcode::kCheckedUint32Bounds
                                                | IrOpcode::kCheckedUint32ToInt32
                                                | IrOpcode::kCheckedUint32ToTaggedSigned
                                                | IrOpcode::kCheckedUint64Bounds
                                                | IrOpcode::kCheckedUint64ToInt32
                                                | IrOpcode::kCheckedUint64ToTaggedSigned => {}
                                                IrOpcode::kCheckedFloat64ToInt32
                                                | IrOpcode::kCheckedFloat64ToAdditiveSafeInteger
                                                | IrOpcode::kCheckedFloat64ToInt64
                                                | IrOpcode::kCheckedTaggedToInt32
                                                | IrOpcode::kCheckedTaggedToAdditiveSafeInteger
                                                | IrOpcode::kCheckedTaggedToInt64 => {
                                                    let ap: *const CheckMinusZeroParameters =
                                                        CheckMinusZeroParametersOf(Node::op(a));
                                                    let bp: *const CheckMinusZeroParameters =
                                                        CheckMinusZeroParametersOf(Node::op(b));
                                                    if CheckMinusZeroParameters::mode(ap)
                                                        != CheckMinusZeroParameters::mode(bp)
                                                    {
                                                        return Subsumption::None_();
                                                    }
                                                }
                                                IrOpcode::kCheckedTaggedToFloat64
                                                | IrOpcode::kCheckedTruncateTaggedToWord32 => {
                                                    let ap: *const CheckTaggedInputParameters =
                                                        CheckTaggedInputParametersOf(Node::op(a));
                                                    let bp: *const CheckTaggedInputParameters =
                                                        CheckTaggedInputParametersOf(Node::op(b));
                                                    // {a} subsumes {b} if the modes are either the same, or {a} is
                                                    // a stricter check.
                                                    if CheckTaggedInputParameters::mode(ap)
                                                        > CheckTaggedInputParameters::mode(bp)
                                                    {
                                                        return Subsumption::None_();
                                                    }
                                                }
                                                _ => return Subsumption::None_(),
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let mut i = Operator::ValueInputCount(Node::op(a));
    while {
        i = i.wrapping_sub(1);
        i
    } >= 0
    {
        if Node::InputAt(a, i) != Node::InputAt(b, i) {
            return Subsumption::None_();
        }
    }
    subsumption
}

pub unsafe fn TypeSubsumes(node: *mut Node, replacement: *mut Node) -> bool {
    if !NodeProperties::IsTyped(node) || !NodeProperties::IsTyped(replacement) {
        // If either node is untyped, we are running during an untyped optimization
        // phase, and replacement is OK.
        return true;
    }
    let node_type = NodeProperties::GetType(node);
    let replacement_type = NodeProperties::GetType(replacement);
    Type::Is(&raw const replacement_type, node_type)
}

impl RedundancyElimination_EffectPathChecks {
    pub unsafe fn LookupCheck(this: *const Self, node: *mut Node, jsgraph: *mut JSGraph) -> *mut Node {
        let mut check = (*this).head_ as *const RedundancyElimination_Check;
        while !check.is_null() {
            let subsumption = CheckSubsumes((*check).node, node, MachineGraph::machine(jsgraph as *const MachineGraph));
            if !subsumption.IsNone() && TypeSubsumes(node, (*check).node) {
                let mut result = (*check).node;
                if subsumption.IsWithConversion() {
                    result = TFGraph::NewNode_Node_ptr(
                        MachineGraph::graph(jsgraph as *const MachineGraph),
                        subsumption.conversion_operator(),
                        result,
                    );
                }
                return result;
            }
            check = (*check).next;
        }
        std::ptr::null_mut::<Node>()
    }

    pub unsafe fn LookupBoundsCheckFor(this: *const Self, node: *mut Node) -> *mut Node {
        let mut check = (*this).head_ as *const RedundancyElimination_Check;
        while !check.is_null() {
            if Node::opcode((*check).node) as i32 == IrOpcode::kCheckBounds as i32
                && Node::InputAt((*check).node, 0) == node
                && TypeSubsumes(node, (*check).node)
                && op_and_CheckBoundsFlags_ref_CheckBoundsFlag(
                    CheckBoundsParameters::flags(CheckBoundsParametersOf(Node::op((*check).node))),
                    check_bounds_flag::kConvertStringAndMinusZero,
                )
                .op_lnot()
            {
                return (*check).node;
            }
            check = (*check).next;
        }
        std::ptr::null_mut::<Node>()
    }
}

impl RedundancyElimination_PathChecksForEffectNodes {
    pub unsafe fn Get(this: *const Self, node: *mut Node) -> *const RedundancyElimination_EffectPathChecks {
        let id = Node::id(node) as usize;
        if id < ZoneVector_const_EffectPathChecks_ptr::size(&raw const (*this).info_for_node_) {
            return *ZoneVector_const_EffectPathChecks_ptr::op_index_const(&raw const (*this).info_for_node_, id);
        }
        std::ptr::null::<RedundancyElimination_EffectPathChecks>()
    }

    pub unsafe fn Set(this: *mut Self, node: *mut Node, checks: *const RedundancyElimination_EffectPathChecks) {
        let id = Node::id(node) as usize;
        if id >= ZoneVector_const_EffectPathChecks_ptr::size(&raw const (*this).info_for_node_) {
            ZoneVector_const_EffectPathChecks_ptr::resize(
                &raw mut (*this).info_for_node_,
                id.wrapping_add(1),
                &std::ptr::null::<RedundancyElimination_EffectPathChecks>(),
            );
        }
        *ZoneVector_const_EffectPathChecks_ptr::op_index(&raw mut (*this).info_for_node_, id) = checks;
    }
}

impl RedundancyElimination {
    pub unsafe fn ReduceCheckNode(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::GetEffectInput(node, 0);
        let checks = RedundancyElimination_PathChecksForEffectNodes::Get(&raw const (*this).node_checks_, effect);
        // If we do not know anything about the predecessor, do not propagate just yet
        // because we will have to recompute anyway once we compute the predecessor.
        if checks.is_null() {
            return Reducer::NoChange();
        }
        // See if we have another check that dominates us.
        let check = RedundancyElimination_EffectPathChecks::LookupCheck(checks, node, (*this).jsgraph_);
        if !check.is_null() {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                check,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(check);
        }
        // Learn from this check.
        Self::UpdateChecks(this, node, RedundancyElimination_EffectPathChecks::AddCheck(checks, Self::zone(this), node))
    }

    pub unsafe fn ReduceEffectPhi(this: *mut Self, node: *mut Node) -> Reduction {
        let control = NodeProperties::GetControlInput(node, 0);
        if Node::opcode(control) as i32 == IrOpcode::kLoop as i32 {
            // Here we rely on having only reducible loops:
            // The loop entry edge always dominates the header, so we can just use
            // the information from the loop entry edge.
            return Self::TakeChecksFromFirstEffect(this, node);
        }
        // Shortcut for the case when we do not know anything about some input.
        let input_count = Operator::EffectInputCount(Node::op(node));
        for i in 0..input_count {
            let effect = NodeProperties::GetEffectInput(node, i);
            if RedundancyElimination_PathChecksForEffectNodes::Get(&raw const (*this).node_checks_, effect).is_null() {
                return Reducer::NoChange();
            }
        }
        // Make a copy of the first input's checks and merge with the checks
        // from other inputs.
        let checks = RedundancyElimination_EffectPathChecks::Copy_(
            Self::zone(this),
            RedundancyElimination_PathChecksForEffectNodes::Get(
                &raw const (*this).node_checks_,
                NodeProperties::GetEffectInput(node, 0),
            ),
        );
        for i in 1..input_count {
            let input = NodeProperties::GetEffectInput(node, i);
            RedundancyElimination_EffectPathChecks::Merge(
                checks,
                RedundancyElimination_PathChecksForEffectNodes::Get(&raw const (*this).node_checks_, input),
            );
        }
        Self::UpdateChecks(this, node, checks)
    }

    pub unsafe fn ReduceSpeculativeNumberComparison(this: *mut Self, node: *mut Node) -> Reduction {
        let hint = NumberOperationHintOf(Node::op(node));
        let first = NodeProperties::GetValueInput(node, 0);
        let first_type = NodeProperties::GetType(first);
        let second = NodeProperties::GetValueInput(node, 1);
        let second_type = NodeProperties::GetType(second);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let checks = RedundancyElimination_PathChecksForEffectNodes::Get(&raw const (*this).node_checks_, effect);
        // If we do not know anything about the predecessor, do not propagate just yet
        // because we will have to recompute anyway once we compute the predecessor.
        if checks.is_null() {
            return Reducer::NoChange();
        }
        // Avoid the potentially expensive lookups below if the {node}
        // has seen non-Smi inputs in the past, which is a clear signal
        // that the comparison is probably not performed on a value that
        // already passed an array bounds check.
        if hint == number_operation_hint::kSignedSmall {
            // Don't bother trying to find a CheckBounds for the {first} input
            // if it's type is already in UnsignedSmall range, since the bounds
            // check is only going to narrow that range further, but the result
            // is not going to make the representation selection any better.
            if !Type::Is(&raw const first_type, Type::UnsignedSmall()) {
                let check = RedundancyElimination_EffectPathChecks::LookupBoundsCheckFor(checks, first);
                if !check.is_null() {
                    if !Type::Is(&raw const first_type, NodeProperties::GetType(check)) {
                        // Replace the {first} input with the {check}. This is safe,
                        // despite the fact that {check} can truncate -0 to 0, because
                        // the regular Number comparisons in JavaScript also identify
                        // 0 and -0 (unlike special comparisons as Object.is).
                        NodeProperties::ReplaceValueInput(node, check, 0);
                        return Reducer::Changed(node).FollowedBy(Self::ReduceSpeculativeNumberComparison(this, node));
                    }
                }
            }
            // Don't bother trying to find a CheckBounds for the {second} input
            // if it's type is already in UnsignedSmall range, since the bounds
            // check is only going to narrow that range further, but the result
            // is not going to make the representation selection any better.
            if !Type::Is(&raw const second_type, Type::UnsignedSmall()) {
                let check = RedundancyElimination_EffectPathChecks::LookupBoundsCheckFor(checks, second);
                if !check.is_null() {
                    if !Type::Is(&raw const second_type, NodeProperties::GetType(check)) {
                        // Replace the {second} input with the {check}. This is safe,
                        // despite the fact that {check} can truncate -0 to 0, because
                        // the regular Number comparisons in JavaScript also identify
                        // 0 and -0 (unlike special comparisons as Object.is).
                        NodeProperties::ReplaceValueInput(node, check, 1);
                        return Reducer::Changed(node).FollowedBy(Self::ReduceSpeculativeNumberComparison(this, node));
                    }
                }
            }
        }
        Self::UpdateChecks(this, node, checks)
    }

    pub unsafe fn ReduceSpeculativeNumberOperation(this: *mut Self, node: *mut Node) -> Reduction {
        let first = NodeProperties::GetValueInput(node, 0);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let checks = RedundancyElimination_PathChecksForEffectNodes::Get(&raw const (*this).node_checks_, effect);
        // If we do not know anything about the predecessor, do not propagate just yet
        // because we will have to recompute anyway once we compute the predecessor.
        if checks.is_null() {
            return Reducer::NoChange();
        }
        // Check if there's a CheckBounds operation on {first}
        // in the graph already, which we might be able to
        // reuse here to improve the representation selection
        // for the {node} later on.
        let check = RedundancyElimination_EffectPathChecks::LookupBoundsCheckFor(checks, first);
        if !check.is_null() {
            // Only use the bounds {check} if its type is better
            // than the type of the {first} node, otherwise we
            // would end up replacing NumberConstant inputs with
            // CheckBounds operations, which is kind of pointless.
            if !Type::Is(&NodeProperties::GetType(first), NodeProperties::GetType(check)) {
                NodeProperties::ReplaceValueInput(node, check, 0);
            }
        }
        Self::UpdateChecks(this, node, checks)
    }

    pub unsafe fn ReduceStart(this: *mut Self, node: *mut Node) -> Reduction {
        Self::UpdateChecks(this, node, RedundancyElimination_EffectPathChecks::Empty(Self::zone(this)))
    }

    pub unsafe fn ReduceOtherNode(this: *mut Self, node: *mut Node) -> Reduction {
        if Operator::EffectInputCount(Node::op(node)) == 1 {
            if Operator::EffectOutputCount(Node::op(node)) == 1 {
                return Self::TakeChecksFromFirstEffect(this, node);
            } else {
                // Effect terminators should be handled specially.
                return Reducer::NoChange();
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn TakeChecksFromFirstEffect(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::GetEffectInput(node, 0);
        let checks = RedundancyElimination_PathChecksForEffectNodes::Get(&raw const (*this).node_checks_, effect);
        // If we do not know anything about the predecessor, do not propagate just yet
        // because we will have to recompute anyway once we compute the predecessor.
        if checks.is_null() {
            return Reducer::NoChange();
        }
        // We just propagate the information from the effect input (ideally,
        // we would only revisit effect uses if there is change).
        Self::UpdateChecks(this, node, checks)
    }

    pub unsafe fn UpdateChecks(
        this: *mut Self,
        node: *mut Node,
        checks: *const RedundancyElimination_EffectPathChecks,
    ) -> Reduction {
        let original = RedundancyElimination_PathChecksForEffectNodes::Get(&raw const (*this).node_checks_, node);
        // Only signal that the {node} has Changed, if the information about {checks}
        // has changed wrt. the {original}.
        if checks != original {
            if original.is_null() || !RedundancyElimination_EffectPathChecks::Equals(checks, original) {
                RedundancyElimination_PathChecksForEffectNodes::Set(&raw mut (*this).node_checks_, node, checks);
                return Reducer::Changed(node);
            }
        }
        Reducer::NoChange()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyElimination {
    pub base: AdvancedReducer,
    pub node_checks_: RedundancyElimination_PathChecksForEffectNodes,
    pub jsgraph_: *mut JSGraph,
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyElimination_vtable {
    pub destroy: unsafe fn(*mut RedundancyElimination),
    pub delete: unsafe fn(*mut RedundancyElimination),
    pub reducer_name: unsafe fn(*const RedundancyElimination) -> *const i8,
    pub Finalize: unsafe fn(*mut RedundancyElimination),
    pub Reduce: unsafe fn(*mut RedundancyElimination, *mut Node) -> Reduction,
}

impl rt::Destroy for RedundancyElimination {
    #[inline(always)]
    unsafe fn destroy(this: *mut RedundancyElimination) { RedundancyElimination::dtor(this) }
}

pub static RedundancyElimination_VTABLE: rt::Const<(rt::VTable<RedundancyElimination_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RedundancyElimination_vtable {
            destroy: RedundancyElimination::dtor,
            delete: |p0| unsafe {
                RedundancyElimination::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: RedundancyElimination::reducer_name,
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: RedundancyElimination::Reduce,
        },
    },));

impl RedundancyElimination {
    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"RedundancyElimination".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyElimination_Check {
    pub node: *mut Node,
    pub next: *mut RedundancyElimination_Check,
}

impl RedundancyElimination_Check {
    #[inline]
    pub unsafe fn new(node: *mut Node, next: *mut Self) -> Self { Self { node, next } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyElimination_EffectPathChecks {
    // We keep track of the list length so that we can find the longest
    // common tail easily.
    pub head_: *mut RedundancyElimination_Check,
    pub size_: usize,
}

impl RedundancyElimination_EffectPathChecks {
    #[inline]
    pub unsafe fn new(head: *mut RedundancyElimination_Check, size: usize) -> Self { Self { head_: head, size_: size } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyElimination_PathChecksForEffectNodes {
    pub info_for_node_: ZoneVector_const_EffectPathChecks_ptr,
}

impl RedundancyElimination_PathChecksForEffectNodes {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self { info_for_node_: ZoneVector_const_EffectPathChecks_ptr::new(zone) }
    }
}

impl RedundancyElimination {
    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }
}
