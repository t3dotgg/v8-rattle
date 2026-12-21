// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-properties.cc, src/compiler/node-properties.h

use crate::lib::optional::NULLOPT;
use crate::src::base::flags::bitand_4;
use crate::src::base::hashing::{hash_combine, hash_combine_with_2_args};
use crate::src::base::logging::{check, check_gt, check_le, check_lt, check_ne};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, call_descriptor_of, projection_index_of};
use crate::src::compiler::globals::BaseTaggedness;
use crate::src::compiler::heap_refs::{MapRef, OddballType, OptionalMapRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::map_inference::MapInference;
use crate::src::compiler::node::{Edge, Effect, Node};
use crate::src::compiler::node_matchers::HeapObjectMatcher;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::simplified_operator::{
    check_maps_parameters_of, elements_transition_with_multiple_sources_of, field_access_of, map_guard_maps_of,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::objects::heap_object::HeapObject;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::compiler::heap_refs::HeapObjectRef};

/// A facade that simplifies access to the different kinds of inputs to a node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeProperties {
    pub _empty: u8,
}

/// Walks up the {effect} chain to find a witness that provides map
/// information about the {receiver}. Can look through potentially
/// side effecting nodes.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InferMapsResult {
    /// No maps inferred.
    NoMaps,
    /// Maps can be trusted.
    ReliableMaps,
    /// Maps might have changed (side-effect).
    UnreliableMaps,
}

impl NodeProperties {
    // ---------------------------------------------------------------------------
    // Input layout.
    // Inputs are always arranged in order as follows:
    //     0 [ values, context, frame state, effects, control ] node->InputCount()

    #[inline]
    pub unsafe fn first_value_index(node: Ptr<Node>) -> i32 { 0 }

    #[inline]
    pub unsafe fn first_context_index(node: Ptr<Node>) -> i32 { Self::past_value_index(node) }

    #[inline]
    pub unsafe fn first_frame_state_index(node: Ptr<Node>) -> i32 { Self::past_context_index(node) }

    #[inline]
    pub unsafe fn first_effect_index(node: Ptr<Node>) -> i32 { Self::past_frame_state_index(node) }

    #[inline]
    pub unsafe fn first_control_index(node: Ptr<Node>) -> i32 { Self::past_effect_index(node) }

    #[inline]
    pub unsafe fn past_value_index(node: Ptr<Node>) -> i32 {
        Self::first_value_index(node).wrapping_add(node.op().value_input_count())
    }

    #[inline]
    pub unsafe fn past_context_index(node: Ptr<Node>) -> i32 {
        Self::first_context_index(node).wrapping_add(OperatorProperties::get_context_input_count(node.op()))
    }

    #[inline]
    pub unsafe fn past_frame_state_index(node: Ptr<Node>) -> i32 {
        Self::first_frame_state_index(node).wrapping_add(OperatorProperties::get_frame_state_input_count(node.op()))
    }

    #[inline]
    pub unsafe fn past_effect_index(node: Ptr<Node>) -> i32 {
        Self::first_effect_index(node).wrapping_add(node.op().effect_input_count())
    }

    #[inline]
    pub unsafe fn past_control_index(node: Ptr<Node>) -> i32 {
        Self::first_control_index(node).wrapping_add(node.op().control_input_count())
    }

    // ---------------------------------------------------------------------------
    // Input accessors.

    #[inline]
    pub unsafe fn get_value_input(node: Ptr<Node>, index: i32) -> Ptr<Node> {
        check_le!(0, index, c"0 <= index");
        check_lt!(index, node.op().value_input_count(), c"index < node->op()->ValueInputCount()");
        node.input_at(Self::first_value_index(node).wrapping_add(index))
    }

    #[inline]
    pub unsafe fn get_context_input(node: Ptr<Node>) -> Ptr<Node> {
        check!(OperatorProperties::has_context_input(node.op()), c"OperatorProperties::HasContextInput(node->op())");
        node.input_at(Self::first_context_index(node))
    }

    #[inline]
    pub unsafe fn get_frame_state_input(node: Ptr<Node>) -> Ptr<Node> {
        check!(
            OperatorProperties::has_frame_state_input(node.op()),
            c"OperatorProperties::HasFrameStateInput(node->op())"
        );
        node.input_at(Self::first_frame_state_index(node))
    }

    #[inline]
    pub unsafe fn get_effect_input(node: Ptr<Node>, index: i32) -> Ptr<Node> {
        check_le!(0, index, c"0 <= index");
        check_lt!(index, node.op().effect_input_count(), c"index < node->op()->EffectInputCount()");
        node.input_at(Self::first_effect_index(node).wrapping_add(index))
    }

    #[inline]
    pub unsafe fn get_control_input(node: Ptr<Node>, index: i32) -> Ptr<Node> {
        check_le!(0, index, c"0 <= index");
        check_lt!(index, node.op().control_input_count(), c"index < node->op()->ControlInputCount()");
        node.input_at(Self::first_control_index(node).wrapping_add(index))
    }

    #[inline]
    pub unsafe fn is_control(node: Ptr<Node>) -> bool { IrOpcode::is_control_opcode(node.opcode()) }

    #[inline]
    pub unsafe fn is_constant(node: Ptr<Node>) -> bool { IrOpcode::is_constant_opcode(node.opcode()) }

    #[inline]
    pub unsafe fn is_phi(node: Ptr<Node>) -> bool { IrOpcode::is_phi_opcode(node.opcode()) }

    /// Returns whether the node acts as the identity function on a value
    /// input. The input that is passed through is returned via {out_value}.
    #[inline]
    pub unsafe fn is_value_identity(node: Ptr<Node>, out_value: Ptr<Ptr<Node>>) -> bool {
        match node.opcode() {
            IrOpcodeValue::TypeGuard => {
                if !out_value.is_null() {
                    *out_value.m() = Self::get_value_input(node, 0);
                }
                true
            }
            _ => false,
        }
    }

    // ---------------------------------------------------------------------------
    // Type.

    #[inline]
    pub unsafe fn is_typed(node: Ptr<Node>) -> bool { !node.type_().is_invalid() }

    #[inline]
    // DCHECK(is_typed(node));
    pub unsafe fn get_type(node: Ptr<Node>) -> Type { node.type_() }

    #[inline]
    pub unsafe fn set_type(node: Ptr<Node>, type_: Type) {
        rt::dcheck!(!type_.is_invalid());
        node.set_type(type_);
    }

    #[inline]
    pub unsafe fn remove_type(node: Ptr<Node>) { node.set_type(Type::invalid()); }

    // ---------------------------------------------------------------------------
    // Edge kinds.

    pub unsafe fn is_value_edge(edge: Edge) -> bool {
        let node = edge.from();
        Self::is_input_range(edge, Self::first_value_index(node), node.op().value_input_count())
    }

    pub unsafe fn is_context_edge(edge: Edge) -> bool {
        let node = edge.from();
        Self::is_input_range(
            edge,
            Self::first_context_index(node),
            OperatorProperties::get_context_input_count(node.op()),
        )
    }

    pub unsafe fn is_frame_state_edge(edge: Edge) -> bool {
        let node = edge.from();
        Self::is_input_range(
            edge,
            Self::first_frame_state_index(node),
            OperatorProperties::get_frame_state_input_count(node.op()),
        )
    }

    pub unsafe fn is_effect_edge(edge: Edge) -> bool {
        let node = edge.from();
        Self::is_input_range(edge, Self::first_effect_index(node), node.op().effect_input_count())
    }

    pub unsafe fn is_control_edge(edge: Edge) -> bool {
        let node = edge.from();
        Self::is_input_range(edge, Self::first_control_index(node), node.op().control_input_count())
    }

    /// Determines whether exceptions thrown by the given node are handled locally
    /// within the graph (i.e. an if_exception projection is present). Optionally
    /// the present if_exception projection is returned via {out_exception}.
    pub unsafe fn is_exceptional_call(node: Ptr<Node>, out_exception: Ptr<Ptr<Node>>) -> bool {
        if node.op().has_property(OperatorProperty::NoThrow) {
            return false;
        }
        let range = node.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let edge = begin.deref();
                if !Self::is_control_edge(edge) {
                    break 'next;
                }
                if matches!(edge.from().opcode(), IrOpcodeValue::IfException) {
                    if !out_exception.is_null() {
                        *out_exception.m() = edge.from();
                    }
                    return true;
                }
            }
            begin.inc();
        }
        false
    }

    /// Returns the node producing the successful control output of {node}. This is
    /// the if_success projection of {node} if present and {node} itself otherwise.
    pub unsafe fn find_successful_control_projection(node: Ptr<Node>) -> Ptr<Node> {
        check_gt!(node.op().control_output_count(), 0, c"node->op()->ControlOutputCount() > 0");
        if node.op().has_property(OperatorProperty::NoThrow) {
            return node;
        }
        let range = node.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let edge = begin.deref();
                if !Self::is_control_edge(edge) {
                    break 'next;
                }
                if matches!(edge.from().opcode(), IrOpcodeValue::IfSuccess) {
                    return edge.from();
                }
            }
            begin.inc();
        }
        node
    }

    // ---------------------------------------------------------------------------
    // Miscellaneous mutators.

    pub unsafe fn replace_value_input(node: Ptr<Node>, value: Ptr<Node>, index: i32) {
        check_le!(0, index, c"0 <= index");
        check_lt!(index, node.op().value_input_count(), c"index < node->op()->ValueInputCount()");
        node.replace_input(Self::first_value_index(node).wrapping_add(index), value);
    }

    /// Replaces all value inputs of {node} with the single input {value}.
    pub unsafe fn replace_value_inputs(node: Ptr<Node>, value: Ptr<Node>) {
        let mut value_input_count = node.op().value_input_count();
        check_gt!(value_input_count, 0, c"value_input_count > 0");
        node.replace_input(0, value);
        while {
            value_input_count = value_input_count.wrapping_sub(1);
            value_input_count
        } > 0
        {
            node.remove_input(value_input_count);
        }
    }

    pub unsafe fn replace_context_input(node: Ptr<Node>, context: Ptr<Node>) {
        check!(OperatorProperties::has_context_input(node.op()), c"OperatorProperties::HasContextInput(node->op())");
        node.replace_input(Self::first_context_index(node), context);
    }

    pub unsafe fn replace_control_input(node: Ptr<Node>, control: Ptr<Node>, index: i32) {
        check_le!(0, index, c"0 <= index");
        check_lt!(index, node.op().control_input_count(), c"index < node->op()->ControlInputCount()");
        node.replace_input(Self::first_control_index(node).wrapping_add(index), control);
    }

    pub unsafe fn replace_effect_input(node: Ptr<Node>, effect: Ptr<Node>, index: i32) {
        check_le!(0, index, c"0 <= index");
        check_lt!(index, node.op().effect_input_count(), c"index < node->op()->EffectInputCount()");
        node.replace_input(Self::first_effect_index(node).wrapping_add(index), effect);
    }

    pub unsafe fn replace_frame_state_input(node: Ptr<Node>, frame_state: Ptr<Node>) {
        check!(
            OperatorProperties::has_frame_state_input(node.op()),
            c"OperatorProperties::HasFrameStateInput(node->op())"
        );
        node.replace_input(Self::first_frame_state_index(node), frame_state);
    }

    pub unsafe fn remove_non_value_inputs(node: Ptr<Node>) { node.trim_input_count(node.op().value_input_count()); }

    pub unsafe fn remove_value_inputs(node: Ptr<Node>) {
        let mut value_input_count = node.op().value_input_count();
        while {
            value_input_count = value_input_count.wrapping_sub(1);
            value_input_count
        } >= 0
        {
            node.remove_input(value_input_count);
        }
    }

    /// Merge the control node {node} into the end of the graph, introducing a
    /// merge node or expanding an existing merge node if necessary.
    pub unsafe fn merge_control_to_end(graph: Ptr<TFGraph>, common: Ptr<CommonOperatorBuilder>, node: Ptr<Node>) {
        graph.end().append_input(graph.zone(), node);
        graph.end().set_op(common.end(graph.end().input_count() as usize));
    }

    /// Removes the control node {node} from the end of the graph, reducing the
    /// existing merge node's input count.
    pub unsafe fn remove_control_from_end(graph: Ptr<TFGraph>, common: Ptr<CommonOperatorBuilder>, node: Ptr<Node>) {
        let mut index_to_remove: i32 = -1;
        let mut i: i32 = 0;
        while i < graph.end().op().control_input_count() {
            let index = Self::first_control_index(graph.end()).wrapping_add(i);
            if graph.end().input_at(index) == node {
                index_to_remove = index;
                break;
            }
            i += 1;
        }
        check_ne!(-1, index_to_remove, c"-1 != index_to_remove");
        graph.end().remove_input(index_to_remove);
        graph.end().set_op(common.end(graph.end().input_count() as usize));
    }

    /// Replace all uses of {node} with the given replacement nodes. All occurring
    /// use kinds need to be replaced, {nullptr} is only valid if a use kind is
    /// guaranteed not to exist.
    pub unsafe fn replace_uses(
        node: Ptr<Node>,
        value: Ptr<Node>,
        effect: Ptr<Node>,
        success: Ptr<Node>,
        exception: Ptr<Node>,
    ) {
        // Requires distinguishing between value, effect and control edges.
        let range = node.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let edge = begin.deref();
            if Self::is_control_edge(edge) {
                if matches!(edge.from().opcode(), IrOpcodeValue::IfSuccess) {
                    rt::dcheck!(!success.is_null());
                    edge.update_to(success);
                } else if matches!(edge.from().opcode(), IrOpcodeValue::IfException) {
                    rt::dcheck!(!exception.is_null());
                    edge.update_to(exception);
                } else {
                    rt::dcheck!(!success.is_null());
                    edge.update_to(success);
                }
            } else if Self::is_effect_edge(edge) {
                rt::dcheck!(!effect.is_null());
                edge.update_to(effect);
            } else {
                rt::dcheck!(!value.is_null());
                edge.update_to(value);
            }
            begin.inc();
        }
    }

    /// Safe wrapper to mutate the operator of a node. Checks that the node is
    /// currently in a state that satisfies constraints of the new operator.
    pub unsafe fn change_op(node: Ptr<Node>, new_op: Ptr<Operator>) { node.set_op(new_op); }

    /// Like `ChangeOp`, but without checking constraints.
    pub unsafe fn change_op_unchecked(node: Ptr<Node>, new_op: Ptr<Operator>) { node.set_op(new_op); }

    // ---------------------------------------------------------------------------
    // Miscellaneous utilities.

    /// Find the last frame state that is effect-wise before the given node. This
    /// assumes a linear effect-chain up to a {CheckPoint} node in the graph.
    /// Returns {unreachable_sentinel} if {node} is determined to be unreachable.
    pub unsafe fn find_frame_state_before(node: Ptr<Node>, unreachable_sentinel: Ptr<Node>) -> Ptr<Node> {
        let mut effect = Self::get_effect_input(node, 0);
        while !matches!(effect.opcode(), IrOpcodeValue::Checkpoint) {
            if matches!(effect.opcode(), IrOpcodeValue::Dead) || matches!(effect.opcode(), IrOpcodeValue::Unreachable) {
                return unreachable_sentinel;
            }
            rt::dcheck!(effect.op().has_property(OperatorProperty::NoWrite));
            rt::dcheck!(1 == effect.op().effect_input_count());
            effect = Self::get_effect_input(effect, 0);
        }
        let frame_state = Self::get_frame_state_input(effect);
        frame_state
    }

    /// Collect the output-value projection for the given output index.
    pub unsafe fn find_projection(node: Ptr<Node>, projection_index: usize) -> Ptr<Node> {
        let range = node.uses();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            if matches!(use_.opcode(), IrOpcodeValue::Projection) && projection_index_of(use_.op()) == projection_index
            {
                return use_;
            }
            begin.inc();
        }
        Ptr::null()
    }

    /// Collect the value projections from a node.
    pub unsafe fn collect_value_projections(node: Ptr<Node>, projections: Ptr<Ptr<Node>>, projection_count: usize) {
        let range = node.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let edge = begin.deref();
                if !Self::is_value_edge(edge) {
                    break 'next;
                }
                let use_ = edge.from();
                rt::dcheck!(matches!(use_.opcode(), IrOpcodeValue::Projection));
                *projections.add(projection_index_of(use_.op())).m() = use_;
            }
            begin.inc();
        }
    }

    /// Collect the branch-related projections from a node, such as if_true,
    /// if_false, if_success, if_exception, if_value and if_default.
    ///  - Branch: [ if_true, if_false ]
    ///  - Call  : [ if_success, if_exception ]
    ///  - Switch: [ if_value, ..., if_default ]
    pub unsafe fn collect_control_projections(node: Ptr<Node>, projections: Ptr<Ptr<Node>>, projection_count: usize) {
        let mut if_value_index: usize = 0;
        let range = node.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let edge = begin.deref();
                if !Self::is_control_edge(edge) {
                    break 'next;
                }
                let use_ = edge.from();
                let index: usize;
                match use_.opcode() {
                    IrOpcodeValue::IfTrue => {
                        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Branch));
                        index = 0;
                    }
                    IrOpcodeValue::IfFalse => {
                        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Branch));
                        index = 1;
                    }
                    IrOpcodeValue::IfSuccess => {
                        rt::dcheck!(!node.op().has_property(OperatorProperty::NoThrow));
                        index = 0;
                    }
                    IrOpcodeValue::IfException => {
                        rt::dcheck!(!node.op().has_property(OperatorProperty::NoThrow));
                        index = 1;
                    }
                    IrOpcodeValue::IfValue => {
                        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Switch));
                        index = if_value_index;
                        if_value_index = if_value_index.wrapping_add(1);
                    }
                    IrOpcodeValue::IfDefault => {
                        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Switch));
                        index = projection_count.wrapping_sub(1);
                    }
                    _ => break 'next,
                }
                rt::dcheck!(if_value_index < projection_count);
                rt::dcheck!(index < projection_count);
                // DCHECK_NULL(projections[index]);
                *projections.add(index).m() = use_;
            }
            begin.inc();
        }
    }

    /// Return the MachineRepresentation of a Projection based on its input.
    pub unsafe fn get_projection_type(projection: Ptr<Node>) -> MachineRepresentation {
        let index = projection_index_of(projection.op());
        let input = projection.input_at(0);
        match input.opcode() {
            IrOpcodeValue::Int32AddWithOverflow
            | IrOpcodeValue::Int32SubWithOverflow
            | IrOpcodeValue::Int32MulWithOverflow
            | IrOpcodeValue::Int32AbsWithOverflow => {
                check_le!(index, 1, c"index <= static_cast<size_t>(1)");
                if index == 0 { MachineRepresentation::Word32 } else { MachineRepresentation::Bit }
            }
            IrOpcodeValue::Int64AddWithOverflow
            | IrOpcodeValue::Int64SubWithOverflow
            | IrOpcodeValue::Int64MulWithOverflow
            | IrOpcodeValue::Int64AbsWithOverflow => {
                check_le!(index, 1, c"index <= static_cast<size_t>(1)");
                if index == 0 { MachineRepresentation::Word64 } else { MachineRepresentation::Bit }
            }
            IrOpcodeValue::TryTruncateFloat64ToInt32 | IrOpcodeValue::TryTruncateFloat64ToUint32 => {
                check_le!(index, 1, c"index <= static_cast<size_t>(1)");
                if index == 0 { MachineRepresentation::Word32 } else { MachineRepresentation::Bit }
            }
            IrOpcodeValue::TryTruncateFloat32ToInt64
            | IrOpcodeValue::TryTruncateFloat64ToInt64
            | IrOpcodeValue::TryTruncateFloat64ToUint64
            | IrOpcodeValue::TryTruncateFloat32ToUint64 => {
                check_le!(index, 1, c"index <= static_cast<size_t>(1)");
                if index == 0 { MachineRepresentation::Word64 } else { MachineRepresentation::Bit }
            }
            IrOpcodeValue::Call => {
                let call_descriptor = call_descriptor_of(input.op());
                call_descriptor.get_return_type(index).representation()
            }
            IrOpcodeValue::Int32PairAdd
            | IrOpcodeValue::Int32PairSub
            | IrOpcodeValue::Word32AtomicPairLoad
            | IrOpcodeValue::Word32AtomicPairAdd
            | IrOpcodeValue::Word32AtomicPairSub
            | IrOpcodeValue::Word32AtomicPairAnd
            | IrOpcodeValue::Word32AtomicPairOr
            | IrOpcodeValue::Word32AtomicPairXor
            | IrOpcodeValue::Word32AtomicPairExchange
            | IrOpcodeValue::Word32AtomicPairCompareExchange => {
                check_le!(index, 1, c"index <= static_cast<size_t>(1)");
                MachineRepresentation::Word32
            }
            _ => MachineRepresentation::None,
        }
    }

    /// Checks if two nodes are the same, looking past {CheckHeapObject}.
    pub unsafe fn is_same(mut a: Ptr<Node>, mut b: Ptr<Node>) -> bool {
        loop {
            if matches!(a.opcode(), IrOpcodeValue::CheckHeapObject) || matches!(a.opcode(), IrOpcodeValue::TypeGuard) {
                a = Self::get_value_input(a, 0);
                continue;
            }
            if matches!(b.opcode(), IrOpcodeValue::CheckHeapObject) || matches!(b.opcode(), IrOpcodeValue::TypeGuard) {
                b = Self::get_value_input(b, 0);
                continue;
            }
            return a == b;
        }
    }

    /// Return the initial map of the new-target if the allocation can be inlined.
    pub unsafe fn get_js_create_map(broker: Ptr<JSHeapBroker>, receiver: Ptr<Node>) -> OptionalMapRef {
        rt::dcheck!(
            matches!(receiver.opcode(), IrOpcodeValue::JSCreate)
                || matches!(receiver.opcode(), IrOpcodeValue::JSCreateArray)
        );
        let mtarget = HeapObjectMatcher::new(Self::get_value_input(receiver, 0));
        let mnewtarget = HeapObjectMatcher::new(Self::get_value_input(receiver, 1));
        if mtarget.has_resolved_value()
            && mnewtarget.has_resolved_value()
            && mnewtarget.ref_(broker).is_js_function_with_prototype()
        {
            let target = mtarget.ref_(broker).base;
            let newtarget = mnewtarget.ref_(broker).as_js_function();
            if newtarget.has_initial_map(broker) {
                let initial_map = newtarget.initial_map(broker);
                let ctor = initial_map.get_constructor(broker);
                if ctor.has_value() && Ptr::to(&mut ctor.arrow_object_ref()).arrow().equals(target) {
                    rt::dcheck!(HeapObjectRef::map(&target.as_js_function(), broker).is_constructor());
                    rt::dcheck!(HeapObjectRef::map(&newtarget, broker).is_constructor());
                    return OptionalMapRef::from_ref_map_ref(initial_map);
                }
            }
        }
        OptionalMapRef::from_nullopt_t(NULLOPT)
    }

    /// DO NOT USE infer_maps_unsafe IN NEW CODE. Use MapInference instead.
    pub unsafe fn infer_maps_unsafe(
        broker: Ptr<JSHeapBroker>,
        mut receiver: Ptr<Node>,
        effect: Effect,
        maps_out: Ptr<ZoneCompactSet<MapRef>>,
    ) -> InferMapsResult {
        let m = HeapObjectMatcher::new(receiver);
        if m.has_resolved_value() {
            let ref_ = m.ref_(broker);
            // We don't use ICs for the Array.prototype and the Object.prototype
            // because the runtime has to be able to intercept them properly, so
            // we better make sure that TurboFan doesn't outsmart the system here
            // by storing to elements of either prototype directly.
            //
            // TODO(bmeurer): This can be removed once the Array.prototype and
            // Object.prototype have NO_ELEMENTS elements kind.
            if !ref_.is_js_object() || !ref_.as_js_object().is_array_or_object_prototype(broker) {
                if ref_.map(broker).is_stable() {
                    // The {receiver_map} is only reliable when we install a stability
                    // code dependency.
                    *maps_out.m() = ZoneCompactSet::<MapRef>::with_handle(ref_.map(broker));
                    return InferMapsResult::UnreliableMaps;
                }
            }
        }
        let mut result = InferMapsResult::ReliableMaps;
        loop {
            // Swallow the semicolon.

            match effect.base.opcode() {
                IrOpcodeValue::TypeGuard => {
                    rt::dcheck!(1 == effect.base.arrow().op().effect_input_count());
                    effect.assign(Self::get_effect_input(effect.to_node_ptr(), 0));
                    continue;
                }
                IrOpcodeValue::MapGuard => {
                    let object = Self::get_value_input(effect.to_node_ptr(), 0);
                    if Self::is_same(receiver, object) {
                        *maps_out.m() = *map_guard_maps_of(effect.base.op());
                        return result;
                    }
                }
                IrOpcodeValue::CheckMaps => {
                    let object = Self::get_value_input(effect.to_node_ptr(), 0);
                    if Self::is_same(receiver, object) {
                        *maps_out.m() = *check_maps_parameters_of(effect.base.op()).maps();
                        return result;
                    }
                    // This is subtle: CheckMaps with TryMigrateInstance _can_ write maps,
                    // but it can only transition away from deprecated maps, which should
                    // never be inferable maps, since we eagerly try to find the migration
                    // target of deprecated maps when we see them. It could be that a
                    // previous CheckMaps or other map inference node contains deprecated
                    // maps as of this check, because there could have been a concurrent
                    // deprecation, and this means that we can't CHECK this invariant here;
                    // but, then compilation would fail during finalization thanks to a
                    // check_no_deprecated_maps check.
                }
                IrOpcodeValue::TransitionElementsKindOrCheckMap => {
                    let object = Self::get_value_input(effect.to_node_ptr(), 0);
                    if Self::is_same(receiver, object) {
                        *maps_out.m() = ZoneCompactSet::<MapRef>::with_handle(
                            elements_transition_with_multiple_sources_of(effect.base.op()).target(),
                        );
                        return result;
                    }
                    // `receiver` and `object` might alias, so
                    // TransitionElementsKindOrCheckMaps might change receiver's map.
                    result = InferMapsResult::UnreliableMaps;
                }
                IrOpcodeValue::JSCreate => {
                    if Self::is_same(receiver, effect.to_node_ptr()) {
                        let initial_map = Self::get_js_create_map(broker, receiver);
                        if initial_map.has_value() {
                            *maps_out.m() = ZoneCompactSet::<MapRef>::with_handle(initial_map.value());
                            return result;
                        }
                        // We reached the allocation of the {receiver}.
                        return InferMapsResult::NoMaps;
                    }
                    result = InferMapsResult::UnreliableMaps; // JSCreate can have side-effect.
                }
                IrOpcodeValue::JSCreatePromise => {
                    if Self::is_same(receiver, effect.to_node_ptr()) {
                        *maps_out.m() = ZoneCompactSet::<MapRef>::with_handle(
                            broker.target_native_context().promise_function(broker).initial_map(broker),
                        );
                        return result;
                    }
                }
                IrOpcodeValue::StoreField => {
                    // We only care about store_field of maps.
                    let object = Self::get_value_input(effect.to_node_ptr(), 0);
                    let access = field_access_of(effect.base.op());
                    if matches!(access.base_is_tagged, BaseTaggedness::TaggedBase)
                        && access.offset as usize == offset_of!(HeapObject, map)
                    {
                        if Self::is_same(receiver, object) {
                            let value = Self::get_value_input(effect.to_node_ptr(), 1);
                            let m2 = HeapObjectMatcher::new(value);
                            if m2.has_resolved_value() {
                                *maps_out.m() = ZoneCompactSet::<MapRef>::with_handle(m2.ref_(broker).as_map());
                                return result;
                            }
                        }
                        // Without alias analysis we cannot tell whether this
                        // store_field[map] affects {receiver} or not.
                        result = InferMapsResult::UnreliableMaps;
                    }
                }
                IrOpcodeValue::JSStoreMessage
                | IrOpcodeValue::JSStoreModule
                | IrOpcodeValue::StoreElement
                | IrOpcodeValue::StoreTypedElement => {
                    // These never change the map of objects.
                }
                IrOpcodeValue::FinishRegion => {
                    // finish_region renames the output of allocations, so we need
                    // to update the {receiver} that we are looking for, if the
                    // {receiver} matches the current {effect}.
                    if Self::is_same(receiver, effect.to_node_ptr()) {
                        receiver = Self::get_value_input(effect.to_node_ptr(), 0);
                    }
                    // This never change the map of objects.
                }
                IrOpcodeValue::EffectPhi => {
                    let control = Self::get_control_input(effect.to_node_ptr(), 0);
                    if !matches!(control.opcode(), IrOpcodeValue::Loop) {
                        rt::dcheck!(
                            matches!(control.opcode(), IrOpcodeValue::Dead)
                                || matches!(control.opcode(), IrOpcodeValue::Merge)
                        );
                        return InferMapsResult::NoMaps;
                    }
                    // Continue search for receiver map outside the loop. Since operations
                    // inside the loop may change the map, the result is unreliable.
                    effect.assign(Self::get_effect_input(effect.to_node_ptr(), 0));
                    result = InferMapsResult::UnreliableMaps;
                    continue;
                }
                _ => {
                    rt::dcheck!(1 == effect.base.arrow().op().effect_output_count());
                    if effect.base.op().effect_input_count() != 1 {
                        // Didn't find any appropriate CheckMaps node.
                        return InferMapsResult::NoMaps;
                    }
                    if !effect.base.op().has_property(OperatorProperty::NoWrite) {
                        // Without alias/escape analysis we cannot tell whether this
                        // {effect} affects {receiver} or not.
                        result = InferMapsResult::UnreliableMaps;
                    }
                }
            }
            // Stop walking the effect chain once we hit the definition of
            // the {receiver} along the {effect}s.
            if Self::is_same(receiver, effect.to_node_ptr()) {
                return InferMapsResult::NoMaps;
            }
            // Continue with the next {effect}.
            rt::dcheck!(1 == effect.base.arrow().op().effect_input_count());
            effect.assign(Self::get_effect_input(effect.to_node_ptr(), 0));
        }
    }

    /// Walks up the {effect} chain to check that there's no observable side-effect
    /// between the {effect} and it's {dominator}. Aborts the walk if there's join
    /// in the effect chain.
    pub unsafe fn no_observable_side_effect_between(mut effect: Ptr<Node>, dominator: Ptr<Node>) -> bool {
        while effect != dominator {
            if effect.op().effect_input_count() == 1
                && bitand_4(effect.op().properties(), OperatorProperty::NoWrite).to_mask_type() != 0
            {
                effect = Self::get_effect_input(effect, 0);
            } else {
                return false;
            }
        }
        true
    }

    /// Returns true if the {receiver} can be a primitive value (i.e. is not
    /// definitely a JavaScript object); might walk up the {effect} chain to
    /// find map checks on {receiver}.
    pub unsafe fn can_be_primitive(broker: Ptr<JSHeapBroker>, receiver: Ptr<Node>, effect: Effect) -> bool {
        match receiver.opcode() {
            IrOpcodeValue::JSConstructForwardVarargs
            | IrOpcodeValue::JSConstructForwardAllArgs
            | IrOpcodeValue::JSConstruct
            | IrOpcodeValue::JSConstructWithArrayLike
            | IrOpcodeValue::JSConstructWithSpread
            | IrOpcodeValue::JSCloneObject
            | IrOpcodeValue::JSCreate
            | IrOpcodeValue::JSCreateArguments
            | IrOpcodeValue::JSCreateArray
            | IrOpcodeValue::JSCreateArrayFromIterable
            | IrOpcodeValue::JSCreateArrayIterator
            | IrOpcodeValue::JSCreateAsyncFunctionObject
            | IrOpcodeValue::JSCreateBoundFunction
            | IrOpcodeValue::JSCreateClosure
            | IrOpcodeValue::JSCreateCollectionIterator
            | IrOpcodeValue::JSCreateEmptyLiteralArray
            | IrOpcodeValue::JSCreateEmptyLiteralObject
            | IrOpcodeValue::JSCreateGeneratorObject
            | IrOpcodeValue::JSCreateIterResultObject
            | IrOpcodeValue::JSCreateKeyValueArray
            | IrOpcodeValue::JSCreateLiteralArray
            | IrOpcodeValue::JSCreateLiteralObject
            | IrOpcodeValue::JSCreateLiteralRegExp
            | IrOpcodeValue::JSCreateObject
            | IrOpcodeValue::JSCreateStringWrapper
            | IrOpcodeValue::JSCreatePromise
            | IrOpcodeValue::JSCreateStringIterator
            | IrOpcodeValue::JSCreateTypedArray
            | IrOpcodeValue::JSGetTemplateObject
            | IrOpcodeValue::CheckReceiver
            | IrOpcodeValue::ConvertReceiver
            | IrOpcodeValue::JSGetSuperConstructor
            | IrOpcodeValue::JSToObject => false,
            IrOpcodeValue::HeapConstant => {
                let value = HeapObjectMatcher::new(receiver).ref_(broker);
                value.map(broker).is_primitive_map()
            }
            _ => {
                rt::object!(inference = MapInference::construct(broker, receiver, effect));
                !inference.have_maps() || !inference.all_of_instance_types_are_js_receiver()
            }
        }
    }

    /// Returns true if the {receiver} can be null or undefined. Might walk
    /// up the {effect} chain to find map checks for {receiver}.
    pub unsafe fn can_be_null_or_undefined(broker: Ptr<JSHeapBroker>, receiver: Ptr<Node>, effect: Effect) -> bool {
        if Self::can_be_primitive(broker, receiver, effect) {
            match receiver.opcode() {
                IrOpcodeValue::CheckInternalizedString
                | IrOpcodeValue::CheckNumber
                | IrOpcodeValue::CheckNumberFitsInt32
                | IrOpcodeValue::CheckSmi
                | IrOpcodeValue::CheckString
                | IrOpcodeValue::CheckSymbol
                | IrOpcodeValue::JSToLength
                | IrOpcodeValue::JSToName
                | IrOpcodeValue::JSToNumber
                | IrOpcodeValue::JSToNumberConvertBigInt
                | IrOpcodeValue::JSToNumeric
                | IrOpcodeValue::JSToString
                | IrOpcodeValue::ToBoolean => return false,
                IrOpcodeValue::HeapConstant => {
                    let value = HeapObjectMatcher::new(receiver).ref_(broker);
                    let type_ = value.map(broker).oddball_type(broker);
                    return matches!(type_, OddballType::Null | OddballType::Undefined);
                }
                _ => return true,
            }
        }
        false
    }

    // ---------------------------------------------------------------------------
    // Context.

    /// Walk up the context chain from the given {node} until we reduce the {depth}
    /// to 0 or hit a node that does not extend the context chain ({depth} will be
    /// updated accordingly).
    pub unsafe fn get_outer_context(node: Ptr<Node>, depth: Ptr<usize>) -> Ptr<Node> {
        let mut context = Self::get_context_input(node);
        while *depth > 0 && IrOpcode::is_context_chain_extending_opcode(context.opcode()) {
            context = Self::get_context_input(context);
            *depth.m() = (*depth).wrapping_sub(1);
        }
        context
    }

    pub unsafe fn get_type_or_any(node: Ptr<Node>) -> Type {
        if Self::is_typed(node) { node.type_() } else { Type::any() }
    }

    pub unsafe fn all_value_inputs_are_typed(node: Ptr<Node>) -> bool {
        let input_count = node.op().value_input_count();
        for index in 0..input_count {
            if !Self::is_typed(Self::get_value_input(node, index)) {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn is_input_range(edge: Edge, first: i32, num: i32) -> bool {
        if num == 0 {
            return false;
        }
        let index = edge.index();
        first <= index && index < first.wrapping_add(num)
    }

    /// A corresponding hash function.
    pub unsafe fn hash_code(node: Ptr<Node>) -> usize {
        let mut h = hash_combine(node.op().dyn_hash_code(), Ptr::to(&mut node.input_count()));
        let range = node.inputs();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let input = begin.deref();
            h = hash_combine_with_2_args(h, Ptr::to(&mut input.id()));
            begin.inc();
        }
        h
    }

    /// Check if two nodes have equal operators and reference-equal inputs. Used
    /// for value numbering/hash-consing.
    pub unsafe fn equals(a: Ptr<Node>, b: Ptr<Node>) -> bool {
        rt::dcheck!(!a.is_null());
        rt::dcheck!(!b.is_null());
        rt::dcheck!(!a.op().is_null());
        rt::dcheck!(!b.op().is_null());
        if !a.op().dyn_equals(b.op()) {
            return false;
        }
        if a.input_count() != b.input_count() {
            return false;
        }
        let a_inputs = a.inputs();
        let b_inputs = b.inputs();
        let a_it = a_inputs.begin();
        let b_it = b_inputs.begin();
        let a_end = a_inputs.end();
        while a_it.ne(a_end) {
            rt::dcheck!(!a_it.deref().is_null());
            rt::dcheck!(!b_it.deref().is_null());
            if a_it.deref().id() != b_it.deref().id() {
                return false;
            }
            a_it.inc();
            b_it.inc();
        }
        true
    }
}
