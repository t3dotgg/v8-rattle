// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-properties.cc, src/compiler/node-properties.h

use std::ptr;
use crate::lib::optional::NULLOPT;
use crate::src::base::flags::bitand_4;
use crate::src::base::hashing::{hash_combine, hash_combine_with_2_args_2};
use crate::src::base::logging::{check, check_gt, check_le, check_le_2, check_lt, check_ne_2};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, call_descriptor_of, projection_index_of};
use crate::src::compiler::globals::BaseTaggedness;
use crate::src::compiler::heap_refs::{
    ArrowOperatorHelper, HeapObjectRef, JSFunctionRef, JSObjectRef, MapRef, NativeContextRef, ObjectRef, OddballType,
    OptionalMapRef,
};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::map_inference::MapInference;
use crate::src::compiler::node::{Edge, Effect, InputsConstIterator, Node, UseEdgesIterator, UsesConstIterator};
use crate::src::compiler::node_matchers::{HeapObjectMatcher, ValueMatcher};
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::simplified_operator::{
    CheckMapsParameters, ElementsTransitionWithMultipleSources, check_maps_parameters_of,
    elements_transition_with_multiple_sources_of, field_access_of, map_guard_maps_of,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::objects::heap_object::HeapObject;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use rt::offset_of;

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
    pub unsafe fn first_value_index(node: *const Node) -> i32 { 0 }

    #[inline]
    pub unsafe fn first_context_index(node: *mut Node) -> i32 { Self::past_value_index(node) }

    #[inline]
    pub unsafe fn first_frame_state_index(node: *mut Node) -> i32 { Self::past_context_index(node) }

    #[inline]
    pub unsafe fn first_effect_index(node: *mut Node) -> i32 { Self::past_frame_state_index(node) }

    #[inline]
    pub unsafe fn first_control_index(node: *mut Node) -> i32 { Self::past_effect_index(node) }

    #[inline]
    pub unsafe fn past_value_index(node: *mut Node) -> i32 {
        Self::first_value_index(node).wrapping_add(Operator::value_input_count(Node::op(node)))
    }

    #[inline]
    pub unsafe fn past_context_index(node: *mut Node) -> i32 {
        Self::first_context_index(node).wrapping_add(OperatorProperties::get_context_input_count(Node::op(node)))
    }

    #[inline]
    pub unsafe fn past_frame_state_index(node: *mut Node) -> i32 {
        Self::first_frame_state_index(node)
            .wrapping_add(OperatorProperties::get_frame_state_input_count(Node::op(node)))
    }

    #[inline]
    pub unsafe fn past_effect_index(node: *mut Node) -> i32 {
        Self::first_effect_index(node).wrapping_add(Operator::effect_input_count(Node::op(node)))
    }

    #[inline]
    pub unsafe fn past_control_index(node: *mut Node) -> i32 {
        Self::first_control_index(node).wrapping_add(Operator::control_input_count(Node::op(node)))
    }

    // ---------------------------------------------------------------------------
    // Input accessors.

    #[inline]
    pub unsafe fn get_value_input(node: *mut Node, index: i32) -> *mut Node {
        check_le_2!(0, index, c"0 <= index");
        check_lt!(index, Operator::value_input_count(Node::op(node)), c"index < node->op()->ValueInputCount()");
        Node::input_at(node, Self::first_value_index(node).wrapping_add(index))
    }

    #[inline]
    pub unsafe fn get_context_input(node: *mut Node) -> *mut Node {
        check!(
            OperatorProperties::has_context_input(Node::op(node)),
            c"OperatorProperties::HasContextInput(node->op())"
        );
        Node::input_at(node, Self::first_context_index(node))
    }

    #[inline]
    pub unsafe fn get_frame_state_input(node: *mut Node) -> *mut Node {
        check!(
            OperatorProperties::has_frame_state_input(Node::op(node)),
            c"OperatorProperties::HasFrameStateInput(node->op())"
        );
        Node::input_at(node, Self::first_frame_state_index(node))
    }

    #[inline]
    pub unsafe fn get_effect_input(node: *mut Node, index: i32) -> *mut Node {
        check_le_2!(0, index, c"0 <= index");
        check_lt!(index, Operator::effect_input_count(Node::op(node)), c"index < node->op()->EffectInputCount()");
        Node::input_at(node, Self::first_effect_index(node).wrapping_add(index))
    }

    #[inline]
    pub unsafe fn get_control_input(node: *mut Node, index: i32) -> *mut Node {
        check_le_2!(0, index, c"0 <= index");
        check_lt!(index, Operator::control_input_count(Node::op(node)), c"index < node->op()->ControlInputCount()");
        Node::input_at(node, Self::first_control_index(node).wrapping_add(index))
    }

    #[inline]
    pub unsafe fn is_control(node: *mut Node) -> bool { IrOpcode::is_control_opcode(Node::opcode(node)) }

    #[inline]
    pub unsafe fn is_constant(node: *mut Node) -> bool { IrOpcode::is_constant_opcode(Node::opcode(node)) }

    #[inline]
    pub unsafe fn is_phi(node: *mut Node) -> bool { IrOpcode::is_phi_opcode(Node::opcode(node)) }

    /// Returns whether the node acts as the identity function on a value
    /// input. The input that is passed through is returned via {out_value}.
    #[inline]
    pub unsafe fn is_value_identity(node: *mut Node, out_value: *mut *mut Node) -> bool {
        match Node::opcode(node) {
            IrOpcodeValue::TypeGuard => {
                if !out_value.is_null() {
                    *out_value = Self::get_value_input(node, 0);
                }
                true
            }
            _ => false,
        }
    }

    // ---------------------------------------------------------------------------
    // Type.

    #[inline]
    pub unsafe fn is_typed(node: *const Node) -> bool { !Node::type_(node).is_invalid() }

    #[inline]
    // DCHECK(is_typed(node));
    pub unsafe fn get_type(node: *const Node) -> Type { Node::type_(node) }

    #[inline]
    pub unsafe fn set_type(node: *mut Node, type_: Type) {
        rt::dcheck!(!type_.is_invalid());
        Node::set_type(node, type_);
    }

    #[inline]
    pub unsafe fn remove_type(node: *mut Node) { Node::set_type(node, Type::invalid()); }

    // ---------------------------------------------------------------------------
    // Edge kinds.

    pub unsafe fn is_value_edge(edge: Edge) -> bool {
        let node = edge.from();
        Self::is_input_range(edge, Self::first_value_index(node), Operator::value_input_count(Node::op(node)))
    }

    pub unsafe fn is_context_edge(edge: Edge) -> bool {
        let node = edge.from();
        Self::is_input_range(
            edge,
            Self::first_context_index(node),
            OperatorProperties::get_context_input_count(Node::op(node)),
        )
    }

    pub unsafe fn is_frame_state_edge(edge: Edge) -> bool {
        let node = edge.from();
        Self::is_input_range(
            edge,
            Self::first_frame_state_index(node),
            OperatorProperties::get_frame_state_input_count(Node::op(node)),
        )
    }

    pub unsafe fn is_effect_edge(edge: Edge) -> bool {
        let node = edge.from();
        Self::is_input_range(edge, Self::first_effect_index(node), Operator::effect_input_count(Node::op(node)))
    }

    pub unsafe fn is_control_edge(edge: Edge) -> bool {
        let node = edge.from();
        Self::is_input_range(edge, Self::first_control_index(node), Operator::control_input_count(Node::op(node)))
    }

    /// Determines whether exceptions thrown by the given node are handled locally
    /// within the graph (i.e. an if_exception projection is present). Optionally
    /// the present if_exception projection is returned via {out_exception}.
    pub unsafe fn is_exceptional_call(node: *mut Node, out_exception: *mut *mut Node) -> bool {
        if Operator::has_property(Node::op(node), OperatorProperty::NoThrow) {
            return false;
        }
        let range = Node::use_edges(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let edge = begin.deref();
                if !Self::is_control_edge(edge) {
                    break 'next;
                }
                if matches!(Node::opcode(edge.from()), IrOpcodeValue::IfException) {
                    if !out_exception.is_null() {
                        *out_exception = edge.from();
                    }
                    return true;
                }
            }
            UseEdgesIterator::inc(&raw mut begin);
        }
        false
    }

    /// Returns the node producing the successful control output of {node}. This is
    /// the if_success projection of {node} if present and {node} itself otherwise.
    pub unsafe fn find_successful_control_projection(node: *mut Node) -> *mut Node {
        check_gt!(Operator::control_output_count(Node::op(node)), 0, c"node->op()->ControlOutputCount() > 0");
        if Operator::has_property(Node::op(node), OperatorProperty::NoThrow) {
            return node;
        }
        let range = Node::use_edges(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let edge = begin.deref();
                if !Self::is_control_edge(edge) {
                    break 'next;
                }
                if matches!(Node::opcode(edge.from()), IrOpcodeValue::IfSuccess) {
                    return edge.from();
                }
            }
            UseEdgesIterator::inc(&raw mut begin);
        }
        node
    }

    // ---------------------------------------------------------------------------
    // Miscellaneous mutators.

    pub unsafe fn replace_value_input(node: *mut Node, value: *mut Node, index: i32) {
        check_le_2!(0, index, c"0 <= index");
        check_lt!(index, Operator::value_input_count(Node::op(node)), c"index < node->op()->ValueInputCount()");
        Node::replace_input(node, Self::first_value_index(node).wrapping_add(index), value);
    }

    /// Replaces all value inputs of {node} with the single input {value}.
    pub unsafe fn replace_value_inputs(node: *mut Node, value: *mut Node) {
        let mut value_input_count = Operator::value_input_count(Node::op(node));
        check_gt!(value_input_count, 0, c"value_input_count > 0");
        Node::replace_input(node, 0, value);
        while {
            value_input_count = value_input_count.wrapping_sub(1);
            value_input_count
        } > 0
        {
            Node::remove_input(node, value_input_count);
        }
    }

    pub unsafe fn replace_context_input(node: *mut Node, context: *mut Node) {
        check!(
            OperatorProperties::has_context_input(Node::op(node)),
            c"OperatorProperties::HasContextInput(node->op())"
        );
        Node::replace_input(node, Self::first_context_index(node), context);
    }

    pub unsafe fn replace_control_input(node: *mut Node, control: *mut Node, index: i32) {
        check_le_2!(0, index, c"0 <= index");
        check_lt!(index, Operator::control_input_count(Node::op(node)), c"index < node->op()->ControlInputCount()");
        Node::replace_input(node, Self::first_control_index(node).wrapping_add(index), control);
    }

    pub unsafe fn replace_effect_input(node: *mut Node, effect: *mut Node, index: i32) {
        check_le_2!(0, index, c"0 <= index");
        check_lt!(index, Operator::effect_input_count(Node::op(node)), c"index < node->op()->EffectInputCount()");
        Node::replace_input(node, Self::first_effect_index(node).wrapping_add(index), effect);
    }

    pub unsafe fn replace_frame_state_input(node: *mut Node, frame_state: *mut Node) {
        check!(
            OperatorProperties::has_frame_state_input(Node::op(node)),
            c"OperatorProperties::HasFrameStateInput(node->op())"
        );
        Node::replace_input(node, Self::first_frame_state_index(node), frame_state);
    }

    pub unsafe fn remove_non_value_inputs(node: *mut Node) {
        Node::trim_input_count(node, Operator::value_input_count(Node::op(node)));
    }

    pub unsafe fn remove_value_inputs(node: *mut Node) {
        let mut value_input_count = Operator::value_input_count(Node::op(node));
        while {
            value_input_count = value_input_count.wrapping_sub(1);
            value_input_count
        } >= 0
        {
            Node::remove_input(node, value_input_count);
        }
    }

    /// Merge the control node {node} into the end of the graph, introducing a
    /// merge node or expanding an existing merge node if necessary.
    pub unsafe fn merge_control_to_end(graph: *mut TFGraph, common: *mut CommonOperatorBuilder, node: *mut Node) {
        Node::append_input(TFGraph::end(graph), TFGraph::zone(graph), node);
        Node::set_op(
            TFGraph::end(graph),
            CommonOperatorBuilder::end(common, Node::input_count(TFGraph::end(graph)) as usize),
        );
    }

    /// Removes the control node {node} from the end of the graph, reducing the
    /// existing merge node's input count.
    pub unsafe fn remove_control_from_end(graph: *mut TFGraph, common: *mut CommonOperatorBuilder, node: *mut Node) {
        let mut index_to_remove: i32 = -1;
        let mut i: i32 = 0;
        while i < Operator::control_input_count(Node::op(TFGraph::end(graph))) {
            let index = Self::first_control_index(TFGraph::end(graph)).wrapping_add(i);
            if Node::input_at(TFGraph::end(graph), index) == node {
                index_to_remove = index;
                break;
            }
            i += 1;
        }
        check_ne_2!(-1, index_to_remove, c"-1 != index_to_remove");
        Node::remove_input(TFGraph::end(graph), index_to_remove);
        Node::set_op(
            TFGraph::end(graph),
            CommonOperatorBuilder::end(common, Node::input_count(TFGraph::end(graph)) as usize),
        );
    }

    /// Replace all uses of {node} with the given replacement nodes. All occurring
    /// use kinds need to be replaced, {nullptr} is only valid if a use kind is
    /// guaranteed not to exist.
    pub unsafe fn replace_uses(
        node: *mut Node,
        value: *mut Node,
        effect: *mut Node,
        success: *mut Node,
        exception: *mut Node,
    ) {
        // Requires distinguishing between value, effect and control edges.
        let range = Node::use_edges(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let mut edge = begin.deref();
            if Self::is_control_edge(edge) {
                if matches!(Node::opcode(edge.from()), IrOpcodeValue::IfSuccess) {
                    rt::dcheck!(!success.is_null());
                    Edge::update_to(&raw mut edge, success);
                } else if matches!(Node::opcode(edge.from()), IrOpcodeValue::IfException) {
                    rt::dcheck!(!exception.is_null());
                    Edge::update_to(&raw mut edge, exception);
                } else {
                    rt::dcheck!(!success.is_null());
                    Edge::update_to(&raw mut edge, success);
                }
            } else if Self::is_effect_edge(edge) {
                rt::dcheck!(!effect.is_null());
                Edge::update_to(&raw mut edge, effect);
            } else {
                rt::dcheck!(!value.is_null());
                Edge::update_to(&raw mut edge, value);
            }
            UseEdgesIterator::inc(&raw mut begin);
        }
    }

    /// Safe wrapper to mutate the operator of a node. Checks that the node is
    /// currently in a state that satisfies constraints of the new operator.
    pub unsafe fn change_op(node: *mut Node, new_op: *const Operator) { Node::set_op(node, new_op); }

    /// Like `ChangeOp`, but without checking constraints.
    pub unsafe fn change_op_unchecked(node: *mut Node, new_op: *const Operator) { Node::set_op(node, new_op); }

    // ---------------------------------------------------------------------------
    // Miscellaneous utilities.

    /// Find the last frame state that is effect-wise before the given node. This
    /// assumes a linear effect-chain up to a {CheckPoint} node in the graph.
    /// Returns {unreachable_sentinel} if {node} is determined to be unreachable.
    pub unsafe fn find_frame_state_before(node: *mut Node, unreachable_sentinel: *mut Node) -> *mut Node {
        let mut effect = Self::get_effect_input(node, 0);
        while !matches!(Node::opcode(effect), IrOpcodeValue::Checkpoint) {
            if matches!(Node::opcode(effect), IrOpcodeValue::Dead)
                || matches!(Node::opcode(effect), IrOpcodeValue::Unreachable)
            {
                return unreachable_sentinel;
            }
            rt::dcheck!(Operator::has_property(Node::op(effect), OperatorProperty::NoWrite));
            rt::dcheck!(1 == Operator::effect_input_count(Node::op(effect)));
            effect = Self::get_effect_input(effect, 0);
        }
        let frame_state = Self::get_frame_state_input(effect);
        frame_state
    }

    /// Collect the output-value projection for the given output index.
    pub unsafe fn find_projection(node: *mut Node, projection_index: usize) -> *mut Node {
        let range = Node::uses(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            if matches!(Node::opcode(use_), IrOpcodeValue::Projection)
                && projection_index_of(Node::op(use_)) == projection_index
            {
                return use_;
            }
            UsesConstIterator::inc(&raw mut begin);
        }
        ptr::null_mut()
    }

    /// Collect the value projections from a node.
    pub unsafe fn collect_value_projections(node: *mut Node, projections: *mut *mut Node, projection_count: usize) {
        let range = Node::use_edges(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let edge = begin.deref();
                if !Self::is_value_edge(edge) {
                    break 'next;
                }
                let use_ = edge.from();
                rt::dcheck!(matches!(Node::opcode(use_), IrOpcodeValue::Projection));
                *projections.add(projection_index_of(Node::op(use_))) = use_;
            }
            UseEdgesIterator::inc(&raw mut begin);
        }
    }

    /// Collect the branch-related projections from a node, such as if_true,
    /// if_false, if_success, if_exception, if_value and if_default.
    ///  - Branch: [ if_true, if_false ]
    ///  - Call  : [ if_success, if_exception ]
    ///  - Switch: [ if_value, ..., if_default ]
    pub unsafe fn collect_control_projections(node: *mut Node, projections: *mut *mut Node, projection_count: usize) {
        let mut if_value_index: usize = 0;
        let range = Node::use_edges(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let edge = begin.deref();
                if !Self::is_control_edge(edge) {
                    break 'next;
                }
                let use_ = edge.from();
                let index: usize;
                match Node::opcode(use_) {
                    IrOpcodeValue::IfTrue => {
                        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::Branch));
                        index = 0;
                    }
                    IrOpcodeValue::IfFalse => {
                        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::Branch));
                        index = 1;
                    }
                    IrOpcodeValue::IfSuccess => {
                        rt::dcheck!(!Operator::has_property(Node::op(node), OperatorProperty::NoThrow));
                        index = 0;
                    }
                    IrOpcodeValue::IfException => {
                        rt::dcheck!(!Operator::has_property(Node::op(node), OperatorProperty::NoThrow));
                        index = 1;
                    }
                    IrOpcodeValue::IfValue => {
                        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::Switch));
                        index = if_value_index;
                        if_value_index = if_value_index.wrapping_add(1);
                    }
                    IrOpcodeValue::IfDefault => {
                        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::Switch));
                        index = projection_count.wrapping_sub(1);
                    }
                    _ => break 'next,
                }
                rt::dcheck!(if_value_index < projection_count);
                rt::dcheck!(index < projection_count);
                // DCHECK_NULL(projections[index]);
                *projections.add(index) = use_;
            }
            UseEdgesIterator::inc(&raw mut begin);
        }
    }

    /// Return the MachineRepresentation of a Projection based on its input.
    pub unsafe fn get_projection_type(projection: *const Node) -> MachineRepresentation {
        let index = projection_index_of(Node::op(projection));
        let input = Node::input_at(projection, 0);
        match Node::opcode(input) {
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
                let call_descriptor = call_descriptor_of(Node::op(input));
                CallDescriptor::get_return_type(call_descriptor, index).representation()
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
    pub unsafe fn is_same(mut a: *mut Node, mut b: *mut Node) -> bool {
        loop {
            if matches!(Node::opcode(a), IrOpcodeValue::CheckHeapObject)
                || matches!(Node::opcode(a), IrOpcodeValue::TypeGuard)
            {
                a = Self::get_value_input(a, 0);
                continue;
            }
            if matches!(Node::opcode(b), IrOpcodeValue::CheckHeapObject)
                || matches!(Node::opcode(b), IrOpcodeValue::TypeGuard)
            {
                b = Self::get_value_input(b, 0);
                continue;
            }
            return a == b;
        }
    }

    /// Return the initial map of the new-target if the allocation can be inlined.
    pub unsafe fn get_js_create_map(broker: *mut JSHeapBroker, receiver: *mut Node) -> OptionalMapRef {
        rt::dcheck!(
            matches!(Node::opcode(receiver), IrOpcodeValue::JSCreate)
                || matches!(Node::opcode(receiver), IrOpcodeValue::JSCreateArray)
        );
        let mtarget = HeapObjectMatcher::new(Self::get_value_input(receiver, 0));
        let mnewtarget = HeapObjectMatcher::new(Self::get_value_input(receiver, 1));
        if ValueMatcher::has_resolved_value(&raw const mtarget.base)
            && ValueMatcher::has_resolved_value(&raw const mnewtarget.base)
            && ObjectRef::is_js_function_with_prototype(&HeapObjectMatcher::ref_(&raw const mnewtarget, broker).base)
        {
            let target = HeapObjectMatcher::ref_(&raw const mtarget, broker).base;
            let newtarget = ObjectRef::as_js_function(&HeapObjectMatcher::ref_(&raw const mnewtarget, broker).base);
            if JSFunctionRef::has_initial_map(&raw const newtarget, broker) {
                let initial_map = JSFunctionRef::initial_map(&raw const newtarget, broker);
                let ctor = MapRef::get_constructor(&raw const initial_map, broker);
                if ctor.has_value()
                    && ObjectRef::equals(ArrowOperatorHelper::arrow(&mut ctor.arrow_object_ref()), target)
                {
                    rt::dcheck!(MapRef::is_constructor(&HeapObjectRef::map(
                        &ObjectRef::as_js_function(&raw const target).base.base.base,
                        broker
                    )));
                    rt::dcheck!(MapRef::is_constructor(&HeapObjectRef::map(
                        &raw const newtarget.base.base.base,
                        broker
                    )));
                    return OptionalMapRef::from_ref_map_ref(initial_map);
                }
            }
        }
        OptionalMapRef::from_nullopt_t(NULLOPT)
    }

    /// DO NOT USE infer_maps_unsafe IN NEW CODE. Use MapInference instead.
    pub unsafe fn infer_maps_unsafe(
        broker: *mut JSHeapBroker,
        mut receiver: *mut Node,
        mut effect: Effect,
        maps_out: *mut ZoneCompactSet<MapRef>,
    ) -> InferMapsResult {
        let m = HeapObjectMatcher::new(receiver);
        if ValueMatcher::has_resolved_value(&raw const m.base) {
            let ref_ = HeapObjectMatcher::ref_(&raw const m, broker);
            // We don't use ICs for the Array.prototype and the Object.prototype
            // because the runtime has to be able to intercept them properly, so
            // we better make sure that TurboFan doesn't outsmart the system here
            // by storing to elements of either prototype directly.
            //
            // TODO(bmeurer): This can be removed once the Array.prototype and
            // Object.prototype have NO_ELEMENTS elements kind.
            if !ObjectRef::is_js_object(&raw const ref_.base)
                || !JSObjectRef::is_array_or_object_prototype(&ObjectRef::as_js_object(&raw const ref_.base), broker)
            {
                if MapRef::is_stable(&HeapObjectRef::map(&raw const ref_, broker)) {
                    // The {receiver_map} is only reliable when we install a stability
                    // code dependency.
                    *maps_out = ZoneCompactSet::<MapRef>::with_handle(HeapObjectRef::map(&raw const ref_, broker));
                    return InferMapsResult::UnreliableMaps;
                }
            }
        }
        let mut result = InferMapsResult::ReliableMaps;
        loop {
            // Swallow the semicolon.

            match Node::opcode(effect.base.arrow()) {
                IrOpcodeValue::TypeGuard => {
                    rt::dcheck!(1 == Operator::effect_input_count(Node::op(effect.base.arrow())));
                    Effect::assign(&raw mut effect, Self::get_effect_input(effect.base.to_node_ptr(), 0));
                    continue;
                }
                IrOpcodeValue::MapGuard => {
                    let object = Self::get_value_input(effect.base.to_node_ptr(), 0);
                    if Self::is_same(receiver, object) {
                        *maps_out = *map_guard_maps_of(Node::op(effect.base.arrow()));
                        return result;
                    }
                }
                IrOpcodeValue::CheckMaps => {
                    let object = Self::get_value_input(effect.base.to_node_ptr(), 0);
                    if Self::is_same(receiver, object) {
                        *maps_out = *CheckMapsParameters::maps(check_maps_parameters_of(Node::op(effect.base.arrow())));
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
                    let object = Self::get_value_input(effect.base.to_node_ptr(), 0);
                    if Self::is_same(receiver, object) {
                        *maps_out =
                            ZoneCompactSet::<MapRef>::with_handle(ElementsTransitionWithMultipleSources::target(
                                elements_transition_with_multiple_sources_of(Node::op(effect.base.arrow())),
                            ));
                        return result;
                    }
                    // `receiver` and `object` might alias, so
                    // TransitionElementsKindOrCheckMaps might change receiver's map.
                    result = InferMapsResult::UnreliableMaps;
                }
                IrOpcodeValue::JSCreate => {
                    if Self::is_same(receiver, effect.base.to_node_ptr()) {
                        let initial_map = Self::get_js_create_map(broker, receiver);
                        if initial_map.has_value() {
                            *maps_out = ZoneCompactSet::<MapRef>::with_handle(initial_map.value());
                            return result;
                        }
                        // We reached the allocation of the {receiver}.
                        return InferMapsResult::NoMaps;
                    }
                    result = InferMapsResult::UnreliableMaps; // JSCreate can have side-effect.
                }
                IrOpcodeValue::JSCreatePromise => {
                    if Self::is_same(receiver, effect.base.to_node_ptr()) {
                        *maps_out = ZoneCompactSet::<MapRef>::with_handle(JSFunctionRef::initial_map(
                            &NativeContextRef::promise_function(&JSHeapBroker::target_native_context(broker), broker),
                            broker,
                        ));
                        return result;
                    }
                }
                IrOpcodeValue::StoreField => {
                    // We only care about store_field of maps.
                    let object = Self::get_value_input(effect.base.to_node_ptr(), 0);
                    let access = field_access_of(Node::op(effect.base.arrow()));
                    if matches!((*access).base_is_tagged, BaseTaggedness::TaggedBase)
                        && (*access).offset as usize == offset_of!(HeapObject, map)
                    {
                        if Self::is_same(receiver, object) {
                            let value = Self::get_value_input(effect.base.to_node_ptr(), 1);
                            let m2 = HeapObjectMatcher::new(value);
                            if ValueMatcher::has_resolved_value(&raw const m2.base) {
                                *maps_out = ZoneCompactSet::<MapRef>::with_handle(ObjectRef::as_map(
                                    &HeapObjectMatcher::ref_(&raw const m2, broker).base,
                                ));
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
                    if Self::is_same(receiver, effect.base.to_node_ptr()) {
                        receiver = Self::get_value_input(effect.base.to_node_ptr(), 0);
                    }
                    // This never change the map of objects.
                }
                IrOpcodeValue::EffectPhi => {
                    let control = Self::get_control_input(effect.base.to_node_ptr(), 0);
                    if !matches!(Node::opcode(control), IrOpcodeValue::Loop) {
                        rt::dcheck!(
                            matches!(Node::opcode(control), IrOpcodeValue::Dead)
                                || matches!(Node::opcode(control), IrOpcodeValue::Merge)
                        );
                        return InferMapsResult::NoMaps;
                    }
                    // Continue search for receiver map outside the loop. Since operations
                    // inside the loop may change the map, the result is unreliable.
                    Effect::assign(&raw mut effect, Self::get_effect_input(effect.base.to_node_ptr(), 0));
                    result = InferMapsResult::UnreliableMaps;
                    continue;
                }
                _ => {
                    rt::dcheck!(1 == Operator::effect_output_count(Node::op(effect.base.arrow())));
                    if Operator::effect_input_count(Node::op(effect.base.arrow())) != 1 {
                        // Didn't find any appropriate CheckMaps node.
                        return InferMapsResult::NoMaps;
                    }
                    if !Operator::has_property(Node::op(effect.base.arrow()), OperatorProperty::NoWrite) {
                        // Without alias/escape analysis we cannot tell whether this
                        // {effect} affects {receiver} or not.
                        result = InferMapsResult::UnreliableMaps;
                    }
                }
            }
            // Stop walking the effect chain once we hit the definition of
            // the {receiver} along the {effect}s.
            if Self::is_same(receiver, effect.base.to_node_ptr()) {
                return InferMapsResult::NoMaps;
            }
            // Continue with the next {effect}.
            rt::dcheck!(1 == Operator::effect_input_count(Node::op(effect.base.arrow())));
            Effect::assign(&raw mut effect, Self::get_effect_input(effect.base.to_node_ptr(), 0));
        }
    }

    /// Walks up the {effect} chain to check that there's no observable side-effect
    /// between the {effect} and it's {dominator}. Aborts the walk if there's join
    /// in the effect chain.
    pub unsafe fn no_observable_side_effect_between(mut effect: *mut Node, dominator: *mut Node) -> bool {
        while effect != dominator {
            if Operator::effect_input_count(Node::op(effect)) == 1
                && bitand_4(Operator::properties(Node::op(effect)), OperatorProperty::NoWrite).to_mask_type() != 0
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
    pub unsafe fn can_be_primitive(broker: *mut JSHeapBroker, receiver: *mut Node, effect: Effect) -> bool {
        match Node::opcode(receiver) {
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
                let value = HeapObjectMatcher::ref_(&HeapObjectMatcher::new(receiver), broker);
                MapRef::is_primitive_map(&HeapObjectRef::map(&raw const value, broker))
            }
            _ => {
                rt::object!(inference = MapInference::construct(broker, receiver, effect));
                !MapInference::have_maps(inference) || !MapInference::all_of_instance_types_are_js_receiver(inference)
            }
        }
    }

    /// Returns true if the {receiver} can be null or undefined. Might walk
    /// up the {effect} chain to find map checks for {receiver}.
    pub unsafe fn can_be_null_or_undefined(broker: *mut JSHeapBroker, receiver: *mut Node, effect: Effect) -> bool {
        if Self::can_be_primitive(broker, receiver, effect) {
            match Node::opcode(receiver) {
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
                    let value = HeapObjectMatcher::ref_(&HeapObjectMatcher::new(receiver), broker);
                    let type_ = MapRef::oddball_type(&HeapObjectRef::map(&raw const value, broker), broker);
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
    pub unsafe fn get_outer_context(node: *mut Node, depth: *mut usize) -> *mut Node {
        let mut context = Self::get_context_input(node);
        while *depth > 0 && IrOpcode::is_context_chain_extending_opcode(Node::opcode(context)) {
            context = Self::get_context_input(context);
            *depth = (*depth).wrapping_sub(1);
        }
        context
    }

    pub unsafe fn get_type_or_any(node: *const Node) -> Type {
        if Self::is_typed(node) { Node::type_(node) } else { Type::any() }
    }

    pub unsafe fn all_value_inputs_are_typed(node: *mut Node) -> bool {
        let input_count = Operator::value_input_count(Node::op(node));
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
    pub unsafe fn hash_code(node: *mut Node) -> usize {
        let mut h = hash_combine::<usize>(Operator::dyn_hash_code(Node::op(node)), &Node::input_count(node));
        let range = Node::inputs(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let input = begin.deref();
            h = hash_combine_with_2_args_2::<usize, u32>(h, &Node::id(input));
            InputsConstIterator::inc(&raw mut begin);
        }
        h
    }

    /// Check if two nodes have equal operators and reference-equal inputs. Used
    /// for value numbering/hash-consing.
    pub unsafe fn equals(a: *mut Node, b: *mut Node) -> bool {
        rt::dcheck!(!a.is_null());
        rt::dcheck!(!b.is_null());
        rt::dcheck!(!Node::op(a).is_null());
        rt::dcheck!(!Node::op(b).is_null());
        if !Operator::dyn_equals(Node::op(a), Node::op(b)) {
            return false;
        }
        if Node::input_count(a) != Node::input_count(b) {
            return false;
        }
        let a_inputs = Node::inputs(a);
        let b_inputs = Node::inputs(b);
        let mut a_it = a_inputs.begin();
        let mut b_it = b_inputs.begin();
        let a_end = a_inputs.end();
        while a_it.ne(a_end) {
            rt::dcheck!(!a_it.deref().is_null());
            rt::dcheck!(!b_it.deref().is_null());
            if Node::id(a_it.deref()) != Node::id(b_it.deref()) {
                return false;
            }
            InputsConstIterator::inc(&raw mut a_it);
            InputsConstIterator::inc(&raw mut b_it);
        }
        true
    }
}
