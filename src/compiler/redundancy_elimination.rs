// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/redundancy-elimination.cc, src/compiler/redundancy-elimination.h

use std::ptr;
use crate::src::base::flags::bitand_4;
use crate::src::compiler::common_operator::type_guard_type_of;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{
    CheckBoundsParameters, CheckMinusZeroParameters, CheckTaggedInputMode, CheckTaggedInputParameters,
    NumberOperationHint, check_bounds_flag, check_bounds_parameters_of, check_minus_zero_parameters_of,
    check_tagged_input_parameters_of, number_operation_hint_of,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyElimination {
    pub base: AdvancedReducer,
    pub node_checks: PathChecksForEffectNodes,
    pub jsgraph: *mut JSGraph,
    pub zone: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationCheck {
    pub node: *mut Node,
    pub next: *mut RedundancyEliminationCheck,
}

impl RedundancyEliminationCheck {
    #[inline]
    pub unsafe fn new(node: *mut Node, next: *mut Self) -> Self { Self { node, next } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EffectPathChecks {
    /// We keep track of the list length so that we can find the longest
    /// common tail easily.
    pub head: *mut RedundancyEliminationCheck,
    pub size: usize,
}

impl EffectPathChecks {
    #[inline]
    pub unsafe fn new(head: *mut RedundancyEliminationCheck, size: usize) -> Self { Self { head, size } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PathChecksForEffectNodes {
    pub info_for_node: ZoneVector<*const EffectPathChecks>,
}

impl PathChecksForEffectNodes {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { info_for_node: ZoneVector::new(zone) } }
}

impl RedundancyElimination {
    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"RedundancyElimination".as_ptr() }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationVtable {
    pub destroy: unsafe fn(*mut RedundancyElimination),
    pub delete: unsafe fn(*mut RedundancyElimination),
    pub reducer_name: unsafe fn(*const RedundancyElimination) -> *const i8,
    pub finalize: unsafe fn(*mut RedundancyElimination),
    pub reduce: unsafe fn(*mut RedundancyElimination, *mut Node) -> Reduction,
}

impl rt::Destroy for RedundancyElimination {
    #[inline(always)]
    unsafe fn destroy(this: *mut RedundancyElimination) { RedundancyElimination::destroy(this) }
}

pub static REDUNDANCY_ELIMINATION_VTABLE: rt::Const<(rt::VTable<RedundancyEliminationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RedundancyEliminationVtable {
            destroy: RedundancyElimination::destroy,
            delete: |p0| unsafe {
                RedundancyElimination::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: RedundancyElimination::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: RedundancyElimination::reduce,
        },
    },));

impl RedundancyElimination {
    pub unsafe fn construct(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        jsgraph: *mut JSGraph,
        zone: *mut Zone,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = rt::table!(REDUNDANCY_ELIMINATION_VTABLE);
        (*this).node_checks = PathChecksForEffectNodes::new(zone);
        (*this).jsgraph = jsgraph;
        (*this).zone = zone;
    }

    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if !PathChecksForEffectNodes::get(&raw const (*this).node_checks, node).is_null() {
            return Reducer::no_change();
        }
        match Node::opcode(node) {
            // These are not really check nodes, but behave the same in that they can be
            // folded together if repeated with identical inputs.
            IrOpcodeValue::CheckBigInt
            | IrOpcodeValue::CheckedBigIntToBigInt64
            | IrOpcodeValue::CheckBounds
            | IrOpcodeValue::CheckClosure
            | IrOpcodeValue::CheckEqualsInternalizedString
            | IrOpcodeValue::CheckEqualsSymbol
            | IrOpcodeValue::CheckFloat64Hole
            | IrOpcodeValue::CheckHeapObject
            | IrOpcodeValue::CheckIf
            | IrOpcodeValue::CheckInternalizedString
            | IrOpcodeValue::CheckNotTaggedHole
            | IrOpcodeValue::CheckNumber
            | IrOpcodeValue::CheckNumberFitsInt32
            | IrOpcodeValue::CheckReceiver
            | IrOpcodeValue::CheckReceiverOrNullOrUndefined
            | IrOpcodeValue::CheckSmi
            | IrOpcodeValue::CheckString
            | IrOpcodeValue::CheckStringOrStringWrapper
            | IrOpcodeValue::CheckSymbol
            | IrOpcodeValue::TypeGuard
            | IrOpcodeValue::StringCharCodeAt
            | IrOpcodeValue::StringCodePointAt
            | IrOpcodeValue::StringFromCodePointAt
            | IrOpcodeValue::StringSubstring
            | IrOpcodeValue::CheckedInt32Add
            | IrOpcodeValue::CheckedInt32Sub
            | IrOpcodeValue::CheckedInt32Div
            | IrOpcodeValue::CheckedInt32Mod
            | IrOpcodeValue::CheckedUint32Div
            | IrOpcodeValue::CheckedUint32Mod
            | IrOpcodeValue::CheckedInt32Mul
            | IrOpcodeValue::CheckedInt64Add
            | IrOpcodeValue::CheckedAdditiveSafeIntegerAdd
            | IrOpcodeValue::CheckedAdditiveSafeIntegerSub
            | IrOpcodeValue::CheckedInt64Sub
            | IrOpcodeValue::CheckedInt64Mul
            | IrOpcodeValue::CheckedInt64Div
            | IrOpcodeValue::CheckedInt64Mod
            | IrOpcodeValue::CheckedInt32ToTaggedSigned
            | IrOpcodeValue::CheckedInt64ToInt32
            | IrOpcodeValue::CheckedInt64ToAdditiveSafeInteger
            | IrOpcodeValue::CheckedInt64ToTaggedSigned
            | IrOpcodeValue::CheckedUint32Bounds
            | IrOpcodeValue::CheckedUint32ToInt32
            | IrOpcodeValue::CheckedUint32ToTaggedSigned
            | IrOpcodeValue::CheckedUint64Bounds
            | IrOpcodeValue::CheckedUint64ToInt32
            | IrOpcodeValue::CheckedUint64ToInt64
            | IrOpcodeValue::CheckedUint64ToTaggedSigned
            | IrOpcodeValue::CheckedFloat64ToInt32
            | IrOpcodeValue::CheckedFloat64ToInt64
            | IrOpcodeValue::CheckedInt32ToUint64
            | IrOpcodeValue::CheckedInt64ToUint64
            | IrOpcodeValue::CheckedFloat64ToUint64
            | IrOpcodeValue::CheckedFloat64ToAdditiveSafeInteger
            | IrOpcodeValue::CheckedTaggedSignedToInt32
            | IrOpcodeValue::CheckedTaggedToInt32
            | IrOpcodeValue::CheckedTaggedToArrayIndex
            | IrOpcodeValue::CheckedTruncateTaggedToWord32
            | IrOpcodeValue::CheckedTaggedToFloat64
            | IrOpcodeValue::CheckedTaggedToAdditiveSafeInteger
            | IrOpcodeValue::CheckedTaggedToInt64
            | IrOpcodeValue::CheckedTaggedToUint64
            | IrOpcodeValue::CheckedTaggedToTaggedSigned
            | IrOpcodeValue::CheckedTaggedToTaggedPointer
            | IrOpcodeValue::BigIntAdd
            | IrOpcodeValue::BigIntSubtract
            | IrOpcodeValue::BigIntMultiply
            | IrOpcodeValue::BigIntDivide
            | IrOpcodeValue::BigIntModulus
            | IrOpcodeValue::BigIntBitwiseAnd
            | IrOpcodeValue::BigIntBitwiseOr
            | IrOpcodeValue::BigIntBitwiseXor
            | IrOpcodeValue::BigIntShiftLeft
            | IrOpcodeValue::BigIntShiftRight => return Self::reduce_check_node(this, node),
            IrOpcodeValue::SpeculativeNumberEqual
            | IrOpcodeValue::SpeculativeNumberLessThan
            | IrOpcodeValue::SpeculativeNumberLessThanOrEqual => {
                return Self::reduce_speculative_number_comparison(this, node);
            }
            IrOpcodeValue::SpeculativeNumberAdd
            | IrOpcodeValue::SpeculativeNumberSubtract
            | IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd
            | IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract
            | IrOpcodeValue::SpeculativeSmallIntegerAdd
            | IrOpcodeValue::SpeculativeSmallIntegerSubtract
            | IrOpcodeValue::SpeculativeToNumber => return Self::reduce_speculative_number_operation(this, node),
            IrOpcodeValue::EffectPhi => return Self::reduce_effect_phi(this, node),
            IrOpcodeValue::Dead => {}
            IrOpcodeValue::Start => return Self::reduce_start(this, node),
            _ => return Self::reduce_other_node(this, node),
        }
        Reducer::no_change()
    }
}

impl EffectPathChecks {
    pub unsafe fn copy(zone: *mut Zone, checks: *const Self) -> *mut Self { Zone::make(zone, *checks) }

    pub unsafe fn empty(zone: *mut Zone) -> *const Self { Zone::make(zone, Self::new(ptr::null_mut(), 0)) }

    pub unsafe fn equals(this: *const Self, that: *const Self) -> bool {
        if (*this).size != (*that).size {
            return false;
        }
        let mut this_head = (*this).head;
        let mut that_head = (*that).head;
        while this_head != that_head {
            if (*this_head).node != (*that_head).node {
                return false;
            }
            this_head = (*this_head).next;
            that_head = (*that_head).next;
        }
        true
    }

    pub unsafe fn merge(this: *mut Self, that: *const Self) {
        // Change the current check list to a longest common tail of this check
        // list and the other list.

        // First, we throw away the prefix of the longer list, so that
        // we have lists of the same length.
        let mut that_head = (*that).head;
        let mut that_size = (*that).size;
        while that_size > (*this).size {
            that_head = (*that_head).next;
            that_size -= 1;
        }
        while (*this).size > that_size {
            (*this).head = (*(*this).head).next;
            (*this).size = (*this).size.wrapping_sub(1);
        }
        // Then we go through both lists in lock-step until we find
        // the common tail.
        while (*this).head != that_head {
            rt::dcheck!(0 < (*this).size);
            rt::dcheck!(!(*this).head.is_null());
            (*this).size = (*this).size.wrapping_sub(1);
            (*this).head = (*(*this).head).next;
            that_head = (*that_head).next;
        }
    }

    pub unsafe fn add_check(this: *const Self, zone: *mut Zone, node: *mut Node) -> *const Self {
        let head = Zone::make(zone, RedundancyEliminationCheck::new(node, (*this).head));
        Zone::make(zone, Self::new(head, (*this).size.wrapping_add(1)))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Subsumption {
    pub kind: SubsumptionKind,
    pub conversion_op: *const Operator,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SubsumptionKind {
    None,
    Implicit,
    WithConversion,
}

impl Subsumption {
    #[inline]
    pub unsafe fn none() -> Self { Self::new(SubsumptionKind::None, ptr::null()) }

    #[inline]
    pub unsafe fn implicit() -> Self { Self::new(SubsumptionKind::Implicit, ptr::null()) }

    #[inline]
    pub unsafe fn with_conversion(conversion_op: *const Operator) -> Self {
        Self::new(SubsumptionKind::WithConversion, conversion_op)
    }

    #[inline]
    pub unsafe fn is_none(self) -> bool { matches!(self.kind, SubsumptionKind::None) }

    #[inline]
    pub unsafe fn is_with_conversion(self) -> bool { matches!(self.kind, SubsumptionKind::WithConversion) }

    #[inline]
    // DCHECK(is_with_conversion());
    pub unsafe fn conversion_operator(self) -> *const Operator { self.conversion_op }

    #[inline]
    // DCHECK_EQ(kind == Kind::WithConversion, conversion_op != nullptr);
    pub unsafe fn new(kind: SubsumptionKind, conversion_op: *const Operator) -> Self { Self { kind, conversion_op } }
}

/// Does check {a} subsume check {b}?
pub unsafe fn check_subsumes(a: *const Node, b: *const Node, machine: *mut MachineOperatorBuilder) -> Subsumption {
    let mut subsumption = Subsumption::implicit();
    if Node::op(a) != Node::op(b) {
        if matches!(Node::opcode(a), IrOpcodeValue::CheckInternalizedString)
            && matches!(Node::opcode(b), IrOpcodeValue::CheckString)
        {
            // check_internalized_string(node) implies CheckString(node)
        } else if matches!(Node::opcode(a), IrOpcodeValue::CheckString)
            && matches!(Node::opcode(b), IrOpcodeValue::CheckStringOrStringWrapper)
        {
            // CheckString(node) implies CheckStringOrStringWrapper(node)
        } else if matches!(Node::opcode(a), IrOpcodeValue::CheckInternalizedString)
            && matches!(Node::opcode(b), IrOpcodeValue::CheckStringOrStringWrapper)
        {
            // CheckInteralizedString(node) implies CheckStringOrStringWrapper(node)
        } else if matches!(Node::opcode(a), IrOpcodeValue::CheckSmi)
            && matches!(Node::opcode(b), IrOpcodeValue::CheckNumber)
        {
            // CheckSmi(node) implies CheckNumber(node)
        } else if matches!(Node::opcode(a), IrOpcodeValue::CheckSmi)
            && matches!(Node::opcode(b), IrOpcodeValue::CheckNumberFitsInt32)
        {
            // CheckSmi(node) implies check_number_fits_int32(node)
        } else if matches!(Node::opcode(a), IrOpcodeValue::CheckNumberFitsInt32)
            && matches!(Node::opcode(b), IrOpcodeValue::CheckNumber)
        {
            // check_number_fits_int32(node) implies CheckNumber(node)
        } else if matches!(Node::opcode(a), IrOpcodeValue::CheckedTaggedSignedToInt32)
            && matches!(Node::opcode(b), IrOpcodeValue::CheckedTaggedToInt32)
        {
            // checked_tagged_signed_to_int32(node) implies checked_tagged_to_int32(node)
        } else if matches!(Node::opcode(a), IrOpcodeValue::CheckedTaggedSignedToInt32)
            && matches!(Node::opcode(b), IrOpcodeValue::CheckedTaggedToArrayIndex)
        {
            // checked_tagged_signed_to_int32(node) implies
            // checked_tagged_to_array_index(node)
            if MachineOperatorBuilder::is64(machine) {
                // On 64 bit architectures, ArrayIndex is 64 bit.
                subsumption = Subsumption::with_conversion(MachineOperatorBuilder::change_int32_to_int64(machine));
            }
        } else if matches!(Node::opcode(a), IrOpcodeValue::CheckedTaggedToInt32)
            && matches!(Node::opcode(b), IrOpcodeValue::CheckedTaggedToArrayIndex)
        {
            // checked_tagged_to_int32(node) implies checked_tagged_to_array_index(node)
            if MachineOperatorBuilder::is64(machine) {
                // On 64 bit architectures, ArrayIndex is 64 bit.
                subsumption = Subsumption::with_conversion(MachineOperatorBuilder::change_int32_to_int64(machine));
            }
        } else if matches!(Node::opcode(a), IrOpcodeValue::CheckReceiver)
            && matches!(Node::opcode(b), IrOpcodeValue::CheckReceiverOrNullOrUndefined)
        {
            // check_receiver(node) implies check_receiver_or_null_or_undefined(node)
        } else if Node::opcode(a) != Node::opcode(b) {
            return Subsumption::none();
        } else {
            match Node::opcode(a) {
                IrOpcodeValue::CheckBounds
                | IrOpcodeValue::CheckSmi
                | IrOpcodeValue::CheckString
                | IrOpcodeValue::CheckStringOrStringWrapper
                | IrOpcodeValue::CheckNumber
                | IrOpcodeValue::CheckNumberFitsInt32
                | IrOpcodeValue::CheckBigInt
                | IrOpcodeValue::CheckedBigIntToBigInt64 => {}
                IrOpcodeValue::TypeGuard => {
                    let at = type_guard_type_of(Node::op(a));
                    let bt = type_guard_type_of(Node::op(b));
                    // {a}.type has to be narrower than (or equal to) {b}.type for
                    // {b}.type to be a redundant check.
                    if !Type::is(&raw const at, bt) {
                        return Subsumption::none();
                    }
                }
                IrOpcodeValue::CheckedInt32ToTaggedSigned
                | IrOpcodeValue::CheckedInt32ToUint64
                | IrOpcodeValue::CheckedInt64ToUint64
                | IrOpcodeValue::CheckedInt64ToInt32
                | IrOpcodeValue::CheckedInt64ToAdditiveSafeInteger
                | IrOpcodeValue::CheckedInt64ToTaggedSigned
                | IrOpcodeValue::CheckedTaggedSignedToInt32
                | IrOpcodeValue::CheckedTaggedToTaggedPointer
                | IrOpcodeValue::CheckedTaggedToTaggedSigned
                | IrOpcodeValue::CheckedTaggedToArrayIndex
                | IrOpcodeValue::CheckedUint32Bounds
                | IrOpcodeValue::CheckedUint32ToInt32
                | IrOpcodeValue::CheckedUint32ToTaggedSigned
                | IrOpcodeValue::CheckedUint64Bounds
                | IrOpcodeValue::CheckedUint64ToInt32
                | IrOpcodeValue::CheckedUint64ToTaggedSigned => {}
                IrOpcodeValue::CheckedFloat64ToInt32
                | IrOpcodeValue::CheckedFloat64ToAdditiveSafeInteger
                | IrOpcodeValue::CheckedFloat64ToInt64
                | IrOpcodeValue::CheckedTaggedToInt32
                | IrOpcodeValue::CheckedTaggedToAdditiveSafeInteger
                | IrOpcodeValue::CheckedTaggedToInt64 => {
                    let ap = check_minus_zero_parameters_of(Node::op(a));
                    let bp = check_minus_zero_parameters_of(Node::op(b));
                    if CheckMinusZeroParameters::mode(ap) != CheckMinusZeroParameters::mode(bp) {
                        return Subsumption::none();
                    }
                }
                IrOpcodeValue::CheckedTaggedToFloat64 | IrOpcodeValue::CheckedTruncateTaggedToWord32 => {
                    let ap = check_tagged_input_parameters_of(Node::op(a));
                    let bp = check_tagged_input_parameters_of(Node::op(b));
                    // {a} subsumes {b} if the modes are either the same, or {a} is
                    // a stricter check.
                    const { assert!(CheckTaggedInputMode::AdditiveSafeInteger as i32 == 0) };
                    const { assert!(CheckTaggedInputMode::Number as i32 == 1) };
                    const { assert!(CheckTaggedInputMode::NumberOrBoolean as i32 == 2) };
                    const { assert!(CheckTaggedInputMode::NumberOrOddball as i32 == 3) };
                    if CheckTaggedInputParameters::mode(ap) as i32 > CheckTaggedInputParameters::mode(bp) as i32 {
                        return Subsumption::none();
                    }
                }
                // DCHECK(!is_checked_with_feedback(a->op()));
                _ => return Subsumption::none(),
            }
        }
    }
    let mut i = Operator::value_input_count(Node::op(a));
    while {
        i = i.wrapping_sub(1);
        i
    } >= 0
    {
        if Node::input_at(a, i) != Node::input_at(b, i) {
            return Subsumption::none();
        }
    }
    subsumption
}

pub unsafe fn type_subsumes(node: *mut Node, replacement: *mut Node) -> bool {
    if !NodeProperties::is_typed(node) || !NodeProperties::is_typed(replacement) {
        // If either node is untyped, we are running during an untyped optimization
        // phase, and replacement is OK.
        return true;
    }
    let node_type = NodeProperties::get_type(node);
    let replacement_type = NodeProperties::get_type(replacement);
    Type::is(&raw const replacement_type, node_type)
}

impl EffectPathChecks {
    pub unsafe fn lookup_check(this: *const Self, node: *mut Node, jsgraph: *mut JSGraph) -> *mut Node {
        let mut check = (*this).head as *const RedundancyEliminationCheck;
        while !check.is_null() {
            let subsumption =
                check_subsumes((*check).node, node, MachineGraph::machine(jsgraph as *const MachineGraph));
            if !subsumption.is_none() && type_subsumes(node, (*check).node) {
                rt::dcheck!(!Node::is_dead((*check).node));
                let mut result = (*check).node;
                if subsumption.is_with_conversion() {
                    result = TFGraph::new_node_with_node(
                        MachineGraph::graph(jsgraph as *const MachineGraph),
                        subsumption.conversion_operator(),
                        result,
                    );
                }
                return result;
            }
            check = (*check).next;
        }
        ptr::null_mut()
    }

    pub unsafe fn lookup_bounds_check_for(this: *const Self, node: *mut Node) -> *mut Node {
        let mut check = (*this).head as *const RedundancyEliminationCheck;
        while !check.is_null() {
            if matches!(Node::opcode((*check).node), IrOpcodeValue::CheckBounds)
                && Node::input_at((*check).node, 0) == node
                && type_subsumes(node, (*check).node)
                && bitand_4(
                    CheckBoundsParameters::flags(check_bounds_parameters_of(Node::op((*check).node))),
                    check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO,
                )
                .not()
            {
                return (*check).node;
            }
            check = (*check).next;
        }
        ptr::null_mut()
    }
}

impl PathChecksForEffectNodes {
    pub unsafe fn get(this: *const Self, node: *mut Node) -> *const EffectPathChecks {
        let id = Node::id(node) as usize;
        if id < ZoneVector::size(&raw const (*this).info_for_node) {
            return *ZoneVector::index(&raw const (*this).info_for_node, id);
        }
        ptr::null()
    }

    pub unsafe fn set(this: *mut Self, node: *mut Node, checks: *const EffectPathChecks) {
        let id = Node::id(node) as usize;
        if id >= ZoneVector::size(&raw const (*this).info_for_node) {
            ZoneVector::resize_with_value(&raw mut (*this).info_for_node, id + 1, &ptr::null::<EffectPathChecks>());
        }
        *ZoneVector::index_mut(&raw mut (*this).info_for_node, id) = checks;
    }
}

impl RedundancyElimination {
    pub unsafe fn reduce_check_node(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::get_effect_input(node, 0);
        let checks = PathChecksForEffectNodes::get(&raw const (*this).node_checks, effect);
        // If we do not know anything about the predecessor, do not propagate just yet
        // because we will have to recompute anyway once we compute the predecessor.
        if checks.is_null() {
            return Reducer::no_change();
        }
        // See if we have another check that dominates us.
        let check = EffectPathChecks::lookup_check(checks, node, (*this).jsgraph);
        if !check.is_null() {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                check,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            return AdvancedReducer::replace(check);
        }
        // Learn from this check.
        Self::update_checks(this, node, EffectPathChecks::add_check(checks, Self::zone(this), node))
    }

    pub unsafe fn reduce_effect_phi(this: *mut Self, node: *mut Node) -> Reduction {
        let control = NodeProperties::get_control_input(node, 0);
        if matches!(Node::opcode(control), IrOpcodeValue::Loop) {
            // Here we rely on having only reducible loops:
            // The loop entry edge always dominates the header, so we can just use
            // the information from the loop entry edge.
            return Self::take_checks_from_first_effect(this, node);
        }
        rt::dcheck!(matches!(Node::opcode(control), IrOpcodeValue::Merge));
        // Shortcut for the case when we do not know anything about some input.
        let input_count = Operator::effect_input_count(Node::op(node));
        for i in 0..input_count {
            let effect = NodeProperties::get_effect_input(node, i);
            if PathChecksForEffectNodes::get(&raw const (*this).node_checks, effect).is_null() {
                return Reducer::no_change();
            }
        }
        // Make a copy of the first input's checks and merge with the checks
        // from other inputs.
        let checks = EffectPathChecks::copy(
            Self::zone(this),
            PathChecksForEffectNodes::get(&raw const (*this).node_checks, NodeProperties::get_effect_input(node, 0)),
        );
        for i in 1..input_count {
            let input = NodeProperties::get_effect_input(node, i);
            EffectPathChecks::merge(checks, PathChecksForEffectNodes::get(&raw const (*this).node_checks, input));
        }
        Self::update_checks(this, node, checks)
    }

    pub unsafe fn reduce_speculative_number_comparison(this: *mut Self, node: *mut Node) -> Reduction {
        let hint = number_operation_hint_of(Node::op(node));
        let first = NodeProperties::get_value_input(node, 0);
        let first_type = NodeProperties::get_type(first);
        let second = NodeProperties::get_value_input(node, 1);
        let second_type = NodeProperties::get_type(second);
        let effect = NodeProperties::get_effect_input(node, 0);
        let checks = PathChecksForEffectNodes::get(&raw const (*this).node_checks, effect);
        // If we do not know anything about the predecessor, do not propagate just yet
        // because we will have to recompute anyway once we compute the predecessor.
        if checks.is_null() {
            return Reducer::no_change();
        }
        // Avoid the potentially expensive lookups below if the {node}
        // has seen non-Smi inputs in the past, which is a clear signal
        // that the comparison is probably not performed on a value that
        // already passed an array bounds check.
        if matches!(hint, NumberOperationHint::SignedSmall) {
            // Don't bother trying to find a CheckBounds for the {first} input
            // if it's type is already in unsigned_small range, since the bounds
            // check is only going to narrow that range further, but the result
            // is not going to make the representation selection any better.
            if !Type::is(&raw const first_type, Type::unsigned_small()) {
                let check = EffectPathChecks::lookup_bounds_check_for(checks, first);
                if !check.is_null() {
                    if !Type::is(&raw const first_type, NodeProperties::get_type(check)) {
                        // Replace the {first} input with the {check}. This is safe,
                        // despite the fact that {check} can truncate -0 to 0, because
                        // the regular Number comparisons in JavaScript also identify
                        // 0 and -0 (unlike special comparisons as Object.is).
                        NodeProperties::replace_value_input(node, check, 0);
                        return Reducer::changed(node)
                            .followed_by(Self::reduce_speculative_number_comparison(this, node));
                    }
                }
            }
            // Don't bother trying to find a CheckBounds for the {second} input
            // if it's type is already in unsigned_small range, since the bounds
            // check is only going to narrow that range further, but the result
            // is not going to make the representation selection any better.
            if !Type::is(&raw const second_type, Type::unsigned_small()) {
                let check = EffectPathChecks::lookup_bounds_check_for(checks, second);
                if !check.is_null() {
                    if !Type::is(&raw const second_type, NodeProperties::get_type(check)) {
                        // Replace the {second} input with the {check}. This is safe,
                        // despite the fact that {check} can truncate -0 to 0, because
                        // the regular Number comparisons in JavaScript also identify
                        // 0 and -0 (unlike special comparisons as Object.is).
                        NodeProperties::replace_value_input(node, check, 1);
                        return Reducer::changed(node)
                            .followed_by(Self::reduce_speculative_number_comparison(this, node));
                    }
                }
            }
        }
        Self::update_checks(this, node, checks)
    }

    pub unsafe fn reduce_speculative_number_operation(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(
            matches!(Node::opcode(node), IrOpcodeValue::SpeculativeNumberAdd)
                || matches!(Node::opcode(node), IrOpcodeValue::SpeculativeNumberSubtract)
                || matches!(Node::opcode(node), IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd)
                || matches!(Node::opcode(node), IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract)
                || matches!(Node::opcode(node), IrOpcodeValue::SpeculativeSmallIntegerAdd)
                || matches!(Node::opcode(node), IrOpcodeValue::SpeculativeSmallIntegerSubtract)
                || matches!(Node::opcode(node), IrOpcodeValue::SpeculativeToNumber)
        );
        rt::dcheck!(1 == Operator::effect_input_count(Node::op(node)));
        rt::dcheck!(1 == Operator::effect_output_count(Node::op(node)));
        let first = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let checks = PathChecksForEffectNodes::get(&raw const (*this).node_checks, effect);
        // If we do not know anything about the predecessor, do not propagate just yet
        // because we will have to recompute anyway once we compute the predecessor.
        if checks.is_null() {
            return Reducer::no_change();
        }
        // Check if there's a CheckBounds operation on {first}
        // in the graph already, which we might be able to
        // reuse here to improve the representation selection
        // for the {node} later on.
        let check = EffectPathChecks::lookup_bounds_check_for(checks, first);
        if !check.is_null() {
            // Only use the bounds {check} if its type is better
            // than the type of the {first} node, otherwise we
            // would end up replacing NumberConstant inputs with
            // CheckBounds operations, which is kind of pointless.
            if !Type::is(&NodeProperties::get_type(first), NodeProperties::get_type(check)) {
                NodeProperties::replace_value_input(node, check, 0);
            }
        }
        Self::update_checks(this, node, checks)
    }

    pub unsafe fn reduce_start(this: *mut Self, node: *mut Node) -> Reduction {
        Self::update_checks(this, node, EffectPathChecks::empty(Self::zone(this)))
    }

    pub unsafe fn reduce_other_node(this: *mut Self, node: *mut Node) -> Reduction {
        if Operator::effect_input_count(Node::op(node)) == 1 {
            if Operator::effect_output_count(Node::op(node)) == 1 {
                return Self::take_checks_from_first_effect(this, node);
            } else {
                // Effect terminators should be handled specially.
                return Reducer::no_change();
            }
        }
        rt::dcheck!(0 == Operator::effect_input_count(Node::op(node)));
        rt::dcheck!(0 == Operator::effect_output_count(Node::op(node)));
        Reducer::no_change()
    }

    pub unsafe fn take_checks_from_first_effect(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(1 == Operator::effect_output_count(Node::op(node)));
        let effect = NodeProperties::get_effect_input(node, 0);
        let checks = PathChecksForEffectNodes::get(&raw const (*this).node_checks, effect);
        // If we do not know anything about the predecessor, do not propagate just yet
        // because we will have to recompute anyway once we compute the predecessor.
        if checks.is_null() {
            return Reducer::no_change();
        }
        // We just propagate the information from the effect input (ideally,
        // we would only revisit effect uses if there is change).
        Self::update_checks(this, node, checks)
    }

    pub unsafe fn update_checks(this: *mut Self, node: *mut Node, checks: *const EffectPathChecks) -> Reduction {
        let original = PathChecksForEffectNodes::get(&raw const (*this).node_checks, node);
        // Only signal that the {node} has Changed, if the information about {checks}
        // has changed wrt. the {original}.
        if checks != original {
            if original.is_null() || !EffectPathChecks::equals(checks, original) {
                PathChecksForEffectNodes::set(&raw mut (*this).node_checks, node, checks);
                return Reducer::changed(node);
            }
        }
        Reducer::no_change()
    }
}
