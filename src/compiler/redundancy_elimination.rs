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
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{
    CheckTaggedInputMode, NumberOperationHint, check_bounds_flag, check_bounds_parameters_of,
    check_minus_zero_parameters_of, check_tagged_input_parameters_of, number_operation_hint_of,
};
use crate::src::compiler::turbofan_types::Type;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyElimination {
    pub base: AdvancedReducer,
    pub node_checks: PathChecksForEffectNodes,
    pub jsgraph: Ptr<JSGraph>,
    pub zone: Ptr<Zone>,
}

rt::derives!(RedundancyElimination, base: AdvancedReducer);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationCheck {
    pub node: Ptr<Node>,
    pub next: Ptr<RedundancyEliminationCheck>,
}

impl RedundancyEliminationCheck {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>, next: Ptr<Self>) -> Self { Self { node, next } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EffectPathChecks {
    /// We keep track of the list length so that we can find the longest
    /// common tail easily.
    pub head: Ptr<RedundancyEliminationCheck>,
    pub size: usize,
}

impl EffectPathChecks {
    #[inline]
    pub unsafe fn new(head: Ptr<RedundancyEliminationCheck>, size: usize) -> Self { Self { head, size } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PathChecksForEffectNodes {
    pub info_for_node: ZoneVector<Ptr<EffectPathChecks>>,
}

impl PathChecksForEffectNodes {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self { Self { info_for_node: ZoneVector::new(zone) } }
}

impl RedundancyElimination {
    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"RedundancyElimination".p() }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }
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
    unsafe fn destroy(this: *mut RedundancyElimination) { RedundancyElimination::destroy(&*this) }
}

pub static REDUNDANCY_ELIMINATION_VTABLE: rt::Const<(rt::VTable<RedundancyEliminationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RedundancyEliminationVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
            finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
            reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
        },
    },));

impl RedundancyElimination {
    pub unsafe fn construct(&self, editor: Ptr<AdvancedReducerEditor>, jsgraph: Ptr<JSGraph>, zone: Ptr<Zone>) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(REDUNDANCY_ELIMINATION_VTABLE));
        self.m().node_checks = PathChecksForEffectNodes::new(zone);
        self.m().jsgraph = jsgraph;
        self.m().zone = zone;
    }

    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        if !self.node_checks.get(node).is_null() {
            return Reducer::no_change();
        }
        match node.opcode() {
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
            | IrOpcodeValue::BigIntShiftRight => return self.reduce_check_node(node),
            IrOpcodeValue::SpeculativeNumberEqual
            | IrOpcodeValue::SpeculativeNumberLessThan
            | IrOpcodeValue::SpeculativeNumberLessThanOrEqual => {
                return self.reduce_speculative_number_comparison(node);
            }
            IrOpcodeValue::SpeculativeNumberAdd
            | IrOpcodeValue::SpeculativeNumberSubtract
            | IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd
            | IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract
            | IrOpcodeValue::SpeculativeSmallIntegerAdd
            | IrOpcodeValue::SpeculativeSmallIntegerSubtract
            | IrOpcodeValue::SpeculativeToNumber => return self.reduce_speculative_number_operation(node),
            IrOpcodeValue::EffectPhi => return self.reduce_effect_phi(node),
            IrOpcodeValue::Dead => {}
            IrOpcodeValue::Start => return self.reduce_start(node),
            _ => return self.reduce_other_node(node),
        }
        Reducer::no_change()
    }
}

impl EffectPathChecks {
    pub unsafe fn copy(zone: Ptr<Zone>, checks: Ptr<Self>) -> Ptr<Self> { zone.make(*checks) }

    pub unsafe fn empty(zone: Ptr<Zone>) -> Ptr<Self> { zone.make(Self::new(Ptr::null(), 0)) }

    pub unsafe fn equals(&self, that: Ptr<Self>) -> bool {
        if self.size != that.size {
            return false;
        }
        let mut this_head = self.head;
        let mut that_head = that.head;
        while this_head != that_head {
            if this_head.node != that_head.node {
                return false;
            }
            this_head = this_head.next;
            that_head = that_head.next;
        }
        true
    }

    pub unsafe fn merge(&self, that: Ptr<Self>) {
        // Change the current check list to a longest common tail of this check
        // list and the other list.

        // First, we throw away the prefix of the longer list, so that
        // we have lists of the same length.
        let mut that_head = that.head;
        let mut that_size = that.size;
        while that_size > self.size {
            that_head = that_head.next;
            that_size -= 1;
        }
        while self.size > that_size {
            self.m().head = self.head.next;
            self.m().size = self.size.wrapping_sub(1);
        }
        // Then we go through both lists in lock-step until we find
        // the common tail.
        while self.head != that_head {
            rt::dcheck!(0 < self.size);
            rt::dcheck!(!self.head.is_null());
            self.m().size = self.size.wrapping_sub(1);
            self.m().head = self.head.next;
            that_head = that_head.next;
        }
    }

    pub unsafe fn add_check(&self, zone: Ptr<Zone>, node: Ptr<Node>) -> Ptr<Self> {
        let head = zone.make(RedundancyEliminationCheck::new(node, self.head));
        zone.make(Self::new(head, self.size.wrapping_add(1)))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Subsumption {
    pub kind: SubsumptionKind,
    pub conversion_op: Ptr<Operator>,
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
    pub unsafe fn none() -> Self { Self::new(SubsumptionKind::None, Ptr::null()) }

    #[inline]
    pub unsafe fn implicit() -> Self { Self::new(SubsumptionKind::Implicit, Ptr::null()) }

    #[inline]
    pub unsafe fn with_conversion(conversion_op: Ptr<Operator>) -> Self {
        Self::new(SubsumptionKind::WithConversion, conversion_op)
    }

    #[inline]
    pub unsafe fn is_none(self) -> bool { matches!(self.kind, SubsumptionKind::None) }

    #[inline]
    pub unsafe fn is_with_conversion(self) -> bool { matches!(self.kind, SubsumptionKind::WithConversion) }

    #[inline]
    // DCHECK(is_with_conversion());
    pub unsafe fn conversion_operator(self) -> Ptr<Operator> { self.conversion_op }

    #[inline]
    // DCHECK_EQ(kind == Kind::WithConversion, conversion_op != nullptr);
    pub unsafe fn new(kind: SubsumptionKind, conversion_op: Ptr<Operator>) -> Self { Self { kind, conversion_op } }
}

/// Does check {a} subsume check {b}?
pub unsafe fn check_subsumes(a: Ptr<Node>, b: Ptr<Node>, machine: Ptr<MachineOperatorBuilder>) -> Subsumption {
    let mut subsumption = Subsumption::implicit();
    if a.op() != b.op() {
        if matches!(a.opcode(), IrOpcodeValue::CheckInternalizedString)
            && matches!(b.opcode(), IrOpcodeValue::CheckString)
        {
            // check_internalized_string(node) implies CheckString(node)
        } else if matches!(a.opcode(), IrOpcodeValue::CheckString)
            && matches!(b.opcode(), IrOpcodeValue::CheckStringOrStringWrapper)
        {
            // CheckString(node) implies CheckStringOrStringWrapper(node)
        } else if matches!(a.opcode(), IrOpcodeValue::CheckInternalizedString)
            && matches!(b.opcode(), IrOpcodeValue::CheckStringOrStringWrapper)
        {
            // CheckInteralizedString(node) implies CheckStringOrStringWrapper(node)
        } else if matches!(a.opcode(), IrOpcodeValue::CheckSmi) && matches!(b.opcode(), IrOpcodeValue::CheckNumber) {
            // CheckSmi(node) implies CheckNumber(node)
        } else if matches!(a.opcode(), IrOpcodeValue::CheckSmi)
            && matches!(b.opcode(), IrOpcodeValue::CheckNumberFitsInt32)
        {
            // CheckSmi(node) implies check_number_fits_int32(node)
        } else if matches!(a.opcode(), IrOpcodeValue::CheckNumberFitsInt32)
            && matches!(b.opcode(), IrOpcodeValue::CheckNumber)
        {
            // check_number_fits_int32(node) implies CheckNumber(node)
        } else if matches!(a.opcode(), IrOpcodeValue::CheckedTaggedSignedToInt32)
            && matches!(b.opcode(), IrOpcodeValue::CheckedTaggedToInt32)
        {
            // checked_tagged_signed_to_int32(node) implies checked_tagged_to_int32(node)
        } else if matches!(a.opcode(), IrOpcodeValue::CheckedTaggedSignedToInt32)
            && matches!(b.opcode(), IrOpcodeValue::CheckedTaggedToArrayIndex)
        {
            // checked_tagged_signed_to_int32(node) implies
            // checked_tagged_to_array_index(node)
            if machine.is64() {
                // On 64 bit architectures, ArrayIndex is 64 bit.
                subsumption = Subsumption::with_conversion(machine.change_int32_to_int64());
            }
        } else if matches!(a.opcode(), IrOpcodeValue::CheckedTaggedToInt32)
            && matches!(b.opcode(), IrOpcodeValue::CheckedTaggedToArrayIndex)
        {
            // checked_tagged_to_int32(node) implies checked_tagged_to_array_index(node)
            if machine.is64() {
                // On 64 bit architectures, ArrayIndex is 64 bit.
                subsumption = Subsumption::with_conversion(machine.change_int32_to_int64());
            }
        } else if matches!(a.opcode(), IrOpcodeValue::CheckReceiver)
            && matches!(b.opcode(), IrOpcodeValue::CheckReceiverOrNullOrUndefined)
        {
            // check_receiver(node) implies check_receiver_or_null_or_undefined(node)
        } else if a.opcode() != b.opcode() {
            return Subsumption::none();
        } else {
            match a.opcode() {
                IrOpcodeValue::CheckBounds
                | IrOpcodeValue::CheckSmi
                | IrOpcodeValue::CheckString
                | IrOpcodeValue::CheckStringOrStringWrapper
                | IrOpcodeValue::CheckNumber
                | IrOpcodeValue::CheckNumberFitsInt32
                | IrOpcodeValue::CheckBigInt
                | IrOpcodeValue::CheckedBigIntToBigInt64 => {}
                IrOpcodeValue::TypeGuard => {
                    let at = type_guard_type_of(a.op());
                    let bt = type_guard_type_of(b.op());
                    // {a}.type has to be narrower than (or equal to) {b}.type for
                    // {b}.type to be a redundant check.
                    if !at.is(bt) {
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
                    let ap = check_minus_zero_parameters_of(a.op());
                    let bp = check_minus_zero_parameters_of(b.op());
                    if ap.mode() != bp.mode() {
                        return Subsumption::none();
                    }
                }
                IrOpcodeValue::CheckedTaggedToFloat64 | IrOpcodeValue::CheckedTruncateTaggedToWord32 => {
                    let ap = check_tagged_input_parameters_of(a.op());
                    let bp = check_tagged_input_parameters_of(b.op());
                    // {a} subsumes {b} if the modes are either the same, or {a} is
                    // a stricter check.
                    const { assert!(CheckTaggedInputMode::AdditiveSafeInteger as i32 == 0) };
                    const { assert!(CheckTaggedInputMode::Number as i32 == 1) };
                    const { assert!(CheckTaggedInputMode::NumberOrBoolean as i32 == 2) };
                    const { assert!(CheckTaggedInputMode::NumberOrOddball as i32 == 3) };
                    if ap.mode() as i32 > bp.mode() as i32 {
                        return Subsumption::none();
                    }
                }
                // DCHECK(!is_checked_with_feedback(a->op()));
                _ => return Subsumption::none(),
            }
        }
    }
    let mut i = a.op().value_input_count();
    while {
        i = i.wrapping_sub(1);
        i
    } >= 0
    {
        if a.input_at(i) != b.input_at(i) {
            return Subsumption::none();
        }
    }
    subsumption
}

pub unsafe fn type_subsumes(node: Ptr<Node>, replacement: Ptr<Node>) -> bool {
    if !NodeProperties::is_typed(node) || !NodeProperties::is_typed(replacement) {
        // If either node is untyped, we are running during an untyped optimization
        // phase, and replacement is OK.
        return true;
    }
    let node_type = NodeProperties::get_type(node);
    let replacement_type = NodeProperties::get_type(replacement);
    replacement_type.is(node_type)
}

impl EffectPathChecks {
    pub unsafe fn lookup_check(&self, node: Ptr<Node>, jsgraph: Ptr<JSGraph>) -> Ptr<Node> {
        let mut check = self.head;
        while !check.is_null() {
            let subsumption = check_subsumes(check.node, node, jsgraph.machine());
            if !subsumption.is_none() && type_subsumes(node, check.node) {
                rt::dcheck!(!check.node.is_dead());
                let mut result = check.node;
                if subsumption.is_with_conversion() {
                    result = jsgraph.graph().new_node_with_node(subsumption.conversion_operator(), result);
                }
                return result;
            }
            check = check.next;
        }
        Ptr::null()
    }

    pub unsafe fn lookup_bounds_check_for(&self, node: Ptr<Node>) -> Ptr<Node> {
        let mut check = self.head;
        while !check.is_null() {
            if matches!(check.node.opcode(), IrOpcodeValue::CheckBounds)
                && check.node.input_at(0) == node
                && type_subsumes(node, check.node)
                && bitand_4(
                    check_bounds_parameters_of(check.node.op()).flags(),
                    check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO,
                )
                .not()
            {
                return check.node;
            }
            check = check.next;
        }
        Ptr::null()
    }
}

impl PathChecksForEffectNodes {
    pub unsafe fn get(&self, node: Ptr<Node>) -> Ptr<EffectPathChecks> {
        let id = node.id() as usize;
        if id < self.info_for_node.size() {
            return *self.info_for_node.index(id);
        }
        Ptr::null()
    }

    pub unsafe fn set(&self, node: Ptr<Node>, checks: Ptr<EffectPathChecks>) {
        let id = node.id() as usize;
        if id >= self.info_for_node.size() {
            self.info_for_node.resize_with_value(id + 1, Ptr::to(&mut Ptr::null()));
        }
        *self.info_for_node.index_mut(id).m() = checks;
    }
}

impl RedundancyElimination {
    pub unsafe fn reduce_check_node(&self, node: Ptr<Node>) -> Reduction {
        let effect = NodeProperties::get_effect_input(node, 0);
        let checks = self.node_checks.get(effect);
        // If we do not know anything about the predecessor, do not propagate just yet
        // because we will have to recompute anyway once we compute the predecessor.
        if checks.is_null() {
            return Reducer::no_change();
        }
        // See if we have another check that dominates us.
        let check = checks.lookup_check(node, self.jsgraph);
        if !check.is_null() {
            self.replace_with_value(node, check, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(check);
        }
        // Learn from this check.
        self.update_checks(node, checks.add_check(self.zone(), node))
    }

    pub unsafe fn reduce_effect_phi(&self, node: Ptr<Node>) -> Reduction {
        let control = NodeProperties::get_control_input(node, 0);
        if matches!(control.opcode(), IrOpcodeValue::Loop) {
            // Here we rely on having only reducible loops:
            // The loop entry edge always dominates the header, so we can just use
            // the information from the loop entry edge.
            return self.take_checks_from_first_effect(node);
        }
        rt::dcheck!(matches!(control.opcode(), IrOpcodeValue::Merge));
        // Shortcut for the case when we do not know anything about some input.
        let input_count = node.op().effect_input_count();
        for i in 0..input_count {
            let effect = NodeProperties::get_effect_input(node, i);
            if self.node_checks.get(effect).is_null() {
                return Reducer::no_change();
            }
        }
        // Make a copy of the first input's checks and merge with the checks
        // from other inputs.
        let checks =
            EffectPathChecks::copy(self.zone(), self.node_checks.get(NodeProperties::get_effect_input(node, 0)));
        for i in 1..input_count {
            let input = NodeProperties::get_effect_input(node, i);
            checks.merge(self.node_checks.get(input));
        }
        self.update_checks(node, checks)
    }

    pub unsafe fn reduce_speculative_number_comparison(&self, node: Ptr<Node>) -> Reduction {
        let hint = number_operation_hint_of(node.op());
        let first = NodeProperties::get_value_input(node, 0);
        let first_type = NodeProperties::get_type(first);
        let second = NodeProperties::get_value_input(node, 1);
        let second_type = NodeProperties::get_type(second);
        let effect = NodeProperties::get_effect_input(node, 0);
        let checks = self.node_checks.get(effect);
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
            if !first_type.is(Type::unsigned_small()) {
                let check = checks.lookup_bounds_check_for(first);
                if !check.is_null() {
                    if !first_type.is(NodeProperties::get_type(check)) {
                        // Replace the {first} input with the {check}. This is safe,
                        // despite the fact that {check} can truncate -0 to 0, because
                        // the regular Number comparisons in JavaScript also identify
                        // 0 and -0 (unlike special comparisons as Object.is).
                        NodeProperties::replace_value_input(node, check, 0);
                        return Reducer::changed(node).followed_by(self.reduce_speculative_number_comparison(node));
                    }
                }
            }
            // Don't bother trying to find a CheckBounds for the {second} input
            // if it's type is already in unsigned_small range, since the bounds
            // check is only going to narrow that range further, but the result
            // is not going to make the representation selection any better.
            if !second_type.is(Type::unsigned_small()) {
                let check = checks.lookup_bounds_check_for(second);
                if !check.is_null() {
                    if !second_type.is(NodeProperties::get_type(check)) {
                        // Replace the {second} input with the {check}. This is safe,
                        // despite the fact that {check} can truncate -0 to 0, because
                        // the regular Number comparisons in JavaScript also identify
                        // 0 and -0 (unlike special comparisons as Object.is).
                        NodeProperties::replace_value_input(node, check, 1);
                        return Reducer::changed(node).followed_by(self.reduce_speculative_number_comparison(node));
                    }
                }
            }
        }
        self.update_checks(node, checks)
    }

    pub unsafe fn reduce_speculative_number_operation(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::SpeculativeNumberAdd)
                || matches!(node.opcode(), IrOpcodeValue::SpeculativeNumberSubtract)
                || matches!(node.opcode(), IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd)
                || matches!(node.opcode(), IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract)
                || matches!(node.opcode(), IrOpcodeValue::SpeculativeSmallIntegerAdd)
                || matches!(node.opcode(), IrOpcodeValue::SpeculativeSmallIntegerSubtract)
                || matches!(node.opcode(), IrOpcodeValue::SpeculativeToNumber)
        );
        rt::dcheck!(1 == node.op().effect_input_count());
        rt::dcheck!(1 == node.op().effect_output_count());
        let first = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let checks = self.node_checks.get(effect);
        // If we do not know anything about the predecessor, do not propagate just yet
        // because we will have to recompute anyway once we compute the predecessor.
        if checks.is_null() {
            return Reducer::no_change();
        }
        // Check if there's a CheckBounds operation on {first}
        // in the graph already, which we might be able to
        // reuse here to improve the representation selection
        // for the {node} later on.
        let check = checks.lookup_bounds_check_for(first);
        if !check.is_null() {
            // Only use the bounds {check} if its type is better
            // than the type of the {first} node, otherwise we
            // would end up replacing NumberConstant inputs with
            // CheckBounds operations, which is kind of pointless.
            if !NodeProperties::get_type(first).is(NodeProperties::get_type(check)) {
                NodeProperties::replace_value_input(node, check, 0);
            }
        }
        self.update_checks(node, checks)
    }

    pub unsafe fn reduce_start(&self, node: Ptr<Node>) -> Reduction {
        self.update_checks(node, EffectPathChecks::empty(self.zone()))
    }

    pub unsafe fn reduce_other_node(&self, node: Ptr<Node>) -> Reduction {
        if node.op().effect_input_count() == 1 {
            if node.op().effect_output_count() == 1 {
                return self.take_checks_from_first_effect(node);
            } else {
                // Effect terminators should be handled specially.
                return Reducer::no_change();
            }
        }
        rt::dcheck!(0 == node.op().effect_input_count());
        rt::dcheck!(0 == node.op().effect_output_count());
        Reducer::no_change()
    }

    pub unsafe fn take_checks_from_first_effect(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(1 == node.op().effect_output_count());
        let effect = NodeProperties::get_effect_input(node, 0);
        let checks = self.node_checks.get(effect);
        // If we do not know anything about the predecessor, do not propagate just yet
        // because we will have to recompute anyway once we compute the predecessor.
        if checks.is_null() {
            return Reducer::no_change();
        }
        // We just propagate the information from the effect input (ideally,
        // we would only revisit effect uses if there is change).
        self.update_checks(node, checks)
    }

    pub unsafe fn update_checks(&self, node: Ptr<Node>, checks: Ptr<EffectPathChecks>) -> Reduction {
        let original = self.node_checks.get(node);
        // Only signal that the {node} has Changed, if the information about {checks}
        // has changed wrt. the {original}.
        if checks != original {
            if original.is_null() || !checks.equals(original) {
                self.node_checks.set(node, checks);
                return Reducer::changed(node);
            }
        }
        Reducer::no_change()
    }
}
