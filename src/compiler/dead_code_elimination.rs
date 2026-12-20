// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/dead-code-elimination.cc, src/compiler/dead-code-elimination.h

use std::ptr;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, dead_value_representation_of, phi_representation_of};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::node::{InputsConstIterator, Node, UsesConstIterator};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::NodeVector;
#[cfg(feature = "dchecks")]
use crate::{src::compiler::opcodes::IrOpcode};

/// Propagates {Dead} control and {DeadValue} values through the graph and
/// thereby removes dead code.
/// We detect dead values based on types, replacing uses of nodes with
/// {Type::None()} with {DeadValue}. A pure node (other than a phi) using
/// {DeadValue} is replaced by {DeadValue}. When {DeadValue} hits the effect
/// chain, a crashing {Unreachable} node is inserted and the rest of the effect
/// chain is collapsed. We wait for Turboshaft to prune graphs after
/// {Unreachable}, since this is much easier if there is no floating control.
/// {DeadValue} has an input, which has to have {Type::None()}. This input is
/// important to maintain the dependency on the cause of the unreachable code.
/// {Unreachable} has a value output and {Type::None()} so it can be used by
/// {DeadValue}.
/// {DeadValue} nodes track a {MachineRepresentation} so they can be lowered to a
/// value-producing node. {DeadValue} has the runtime semantics of crashing and
/// behaves like a constant of its representation so it can be used in gap moves.
/// Since phi nodes are the only remaining use of {DeadValue}, this
/// representation is only adjusted for uses by phi nodes.
/// In contrast to {DeadValue}, {Dead} can never remain in the graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeElimination {
    pub base: AdvancedReducer,
    pub graph: *mut TFGraph,
    pub common: *mut CommonOperatorBuilder,
    pub dead: *mut Node,
    pub zone: *mut Zone,
}

impl DeadCodeElimination {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"DeadCodeElimination".as_ptr() }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { (*this).graph }

    #[inline]
    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder { (*this).common }

    #[inline]
    pub unsafe fn dead(this: *const Self) -> *mut Node { (*this).dead }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationVtable {
    pub destroy: unsafe fn(*mut DeadCodeElimination),
    pub delete: unsafe fn(*mut DeadCodeElimination),
    pub reducer_name: unsafe fn(*const DeadCodeElimination) -> *const i8,
    pub finalize: unsafe fn(*mut DeadCodeElimination),
    pub reduce: unsafe fn(*mut DeadCodeElimination, *mut Node) -> Reduction,
}

pub static DEAD_CODE_ELIMINATION_VTABLE: rt::Const<(rt::VTable<DeadCodeEliminationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeadCodeEliminationVtable {
            destroy: DeadCodeElimination::destroy,
            delete: |p0| unsafe {
                DeadCodeElimination::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: DeadCodeElimination::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: DeadCodeElimination::reduce,
        },
    },));

impl DeadCodeElimination {
    pub unsafe fn construct(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        graph: *mut TFGraph,
        common: *mut CommonOperatorBuilder,
        temp_zone: *mut Zone,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = rt::table!(DEAD_CODE_ELIMINATION_VTABLE);
        (*this).graph = graph;
        (*this).common = common;
        (*this).dead = TFGraph::new_node_2(graph, CommonOperatorBuilder::dead(common));
        (*this).zone = temp_zone;
        NodeProperties::set_type((*this).dead, Type::none());
    }
}

/// True if we can guarantee that {node} will never actually produce a value or
/// effect.
pub unsafe fn no_return(node: *mut Node) -> bool {
    matches!(Node::opcode(node), IrOpcodeValue::Dead)
        || matches!(Node::opcode(node), IrOpcodeValue::Unreachable)
        || matches!(Node::opcode(node), IrOpcodeValue::DeadValue)
        || NodeProperties::get_type_or_any(node).is_none()
}

pub unsafe fn find_dead_input(node: *mut Node) -> *mut Node {
    let range = Node::inputs(node);
    let mut begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let input = begin.deref();
        if no_return(input) {
            return input;
        }
        InputsConstIterator::inc(&raw mut begin);
    }
    ptr::null_mut()
}

impl DeadCodeElimination {
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcodeValue::End => Self::reduce_end(this, node),
            IrOpcodeValue::Loop | IrOpcodeValue::Merge => Self::reduce_loop_or_merge(this, node),
            IrOpcodeValue::LoopExit => Self::reduce_loop_exit(this, node),
            IrOpcodeValue::Unreachable | IrOpcodeValue::IfException => {
                Self::reduce_unreachable_or_if_exception(this, node)
            }
            IrOpcodeValue::Phi => Self::reduce_phi(this, node),
            IrOpcodeValue::EffectPhi => Self::reduce_effect_phi(this, node),
            IrOpcodeValue::Deoptimize | IrOpcodeValue::Return | IrOpcodeValue::Terminate | IrOpcodeValue::TailCall => {
                Self::reduce_deoptimize_or_return_or_terminate_or_tail_call(this, node)
            }
            IrOpcodeValue::Throw => Self::propagate_dead_control(this, node),
            IrOpcodeValue::Branch | IrOpcodeValue::Switch => Self::reduce_branch_or_switch(this, node),
            _ => Self::reduce_node(this, node),
        }
    }

    pub unsafe fn propagate_dead_control(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(1 == Operator::control_input_count(Node::op(node)));
        let control = NodeProperties::get_control_input(node, 0);
        if matches!(Node::opcode(control), IrOpcodeValue::Dead) {
            return AdvancedReducer::replace(control);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_end(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::End));
        let inputs = Node::inputs(node);
        rt::dcheck!(1 <= inputs.count());
        let mut live_input_count: i32 = 0;
        for i in 0..inputs.count() {
            let input = inputs.index(i);
            // Skip dead inputs.
            if matches!(Node::opcode(input), IrOpcodeValue::Dead) {
                continue;
            }
            // Compact live inputs.
            if i != live_input_count {
                Node::replace_input(node, live_input_count, input);
            }
            live_input_count = live_input_count.wrapping_add(1);
        }
        if live_input_count == 0 {
            return AdvancedReducer::replace(Self::dead(this));
        } else if live_input_count < inputs.count() {
            Node::trim_input_count(node, live_input_count);
            NodeProperties::change_op(node, CommonOperatorBuilder::end(Self::common(this), live_input_count as usize));
            return Reducer::changed(node);
        }
        rt::dcheck!(inputs.count() == live_input_count);
        Reducer::no_change()
    }

    pub unsafe fn reduce_loop_or_merge(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(IrOpcode::is_merge_opcode(Node::opcode(node)));
        let inputs = Node::inputs(node);
        rt::dcheck!(1 <= inputs.count());
        // Count the number of live inputs to {node} and compact them on the fly, also
        // compacting the inputs of the associated {Phi} and {effect_phi} uses at the
        // same time.  We consider {Loop}s dead even if only the first control input
        // is dead.
        let mut live_input_count: i32 = 0;
        if !matches!(Node::opcode(node), IrOpcodeValue::Loop)
            || !matches!(Node::opcode(Node::input_at(node, 0)), IrOpcodeValue::Dead)
        {
            for i in 0..inputs.count() {
                let input = inputs.index(i);
                // Skip dead inputs.
                if matches!(Node::opcode(input), IrOpcodeValue::Dead) {
                    continue;
                }
                // Compact live inputs.
                if live_input_count != i {
                    Node::replace_input(node, live_input_count, input);
                    let range = Node::uses(node);
                    let mut begin = range.begin();
                    let end = range.end();
                    while begin.ne(end) {
                        let use_ = begin.deref();
                        if NodeProperties::is_phi(use_) {
                            rt::dcheck!(inputs.count().wrapping_add(1) == Node::input_count(use_));
                            Node::replace_input(use_, live_input_count, Node::input_at(use_, i));
                        }
                        UsesConstIterator::inc(&raw mut begin);
                    }
                }
                live_input_count = live_input_count.wrapping_add(1);
            }
        }
        if live_input_count == 0 {
            return AdvancedReducer::replace(Self::dead(this));
        } else if live_input_count == 1 {
            let mut loop_exits = NodeVector::new((*this).zone);
            // Due to compaction above, the live input is at offset 0.
            let range = Node::uses(node);
            let mut begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let use_ = begin.deref();
                if NodeProperties::is_phi(use_) {
                    AdvancedReducer::replace_with_replacement(
                        this as *mut AdvancedReducer,
                        use_,
                        Node::input_at(use_, 0),
                    );
                } else if matches!(Node::opcode(use_), IrOpcodeValue::LoopExit) && Node::input_at(use_, 1) == node {
                    // Remember the loop exits so that we can mark their loop input dead.
                    // This has to be done after the use list iteration so that we do
                    // not mutate the use list while it is being iterated.
                    NodeVector::push_back_copy(&raw mut loop_exits, &raw const use_);
                } else if matches!(Node::opcode(use_), IrOpcodeValue::Terminate) {
                    rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::Loop));
                    AdvancedReducer::replace_with_replacement(this as *mut AdvancedReducer, use_, Self::dead(this));
                }
                UsesConstIterator::inc(&raw mut begin);
            }
            for loop_exit in
                rt::values(NodeVector::begin_mut(&raw mut loop_exits), NodeVector::end_mut(&raw mut loop_exits))
            {
                Node::replace_input(loop_exit, 1, Self::dead(this));
                AdvancedReducer::revisit(this as *mut AdvancedReducer, loop_exit);
            }
            return AdvancedReducer::replace(Node::input_at(node, 0));
        }
        rt::dcheck!(2 <= live_input_count);
        rt::dcheck!(live_input_count <= inputs.count());
        // Trim input count for the {Merge} or {Loop} node.
        if live_input_count < inputs.count() {
            // Trim input counts for all phi uses and revisit them.
            let range = Node::uses(node);
            let mut begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let use_ = begin.deref();
                if NodeProperties::is_phi(use_) {
                    Node::replace_input(use_, live_input_count, node);
                    Self::trim_merge_or_phi(this, use_, live_input_count);
                    AdvancedReducer::revisit(this as *mut AdvancedReducer, use_);
                }
                UsesConstIterator::inc(&raw mut begin);
            }
            Self::trim_merge_or_phi(this, node, live_input_count);
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn remove_loop_exit(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::LoopExit));
        let range = Node::uses(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            if matches!(Node::opcode(use_), IrOpcodeValue::LoopExitValue)
                || matches!(Node::opcode(use_), IrOpcodeValue::LoopExitEffect)
            {
                AdvancedReducer::replace_with_replacement(this as *mut AdvancedReducer, use_, Node::input_at(use_, 0));
            }
            UsesConstIterator::inc(&raw mut begin);
        }
        let control = NodeProperties::get_control_input(node, 0);
        AdvancedReducer::replace_with_replacement(this as *mut AdvancedReducer, node, control);
        AdvancedReducer::replace(control)
    }

    pub unsafe fn reduce_node(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(!IrOpcode::is_graph_terminator(Node::opcode(node)));
        let effect_input_count = Operator::effect_input_count(Node::op(node));
        let control_input_count = Operator::control_input_count(Node::op(node));
        rt::dcheck!(control_input_count <= 1);
        if control_input_count == 1 {
            let reduction = Self::propagate_dead_control(this, node);
            if reduction.changed() {
                return reduction;
            }
        }
        if effect_input_count == 0 && (control_input_count == 0 || Operator::control_output_count(Node::op(node)) == 0)
        {
            return Self::reduce_pure_node(this, node);
        }
        if effect_input_count > 0 {
            return Self::reduce_effect_node(this, node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_phi(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::Phi));
        let reduction = Self::propagate_dead_control(this, node);
        if reduction.changed() {
            return reduction;
        }
        let rep = phi_representation_of(Node::op(node));
        if matches!(rep, MachineRepresentation::None) || NodeProperties::get_type_or_any(node).is_none() {
            return AdvancedReducer::replace(Self::dead_value(this, node, rep));
        }
        let input_count = Operator::value_input_count(Node::op(node));
        for i in 0..input_count {
            let input = NodeProperties::get_value_input(node, i);
            if matches!(Node::opcode(input), IrOpcodeValue::DeadValue)
                && dead_value_representation_of(Node::op(input)) != rep
            {
                NodeProperties::replace_value_input(node, Self::dead_value(this, input, rep), i);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_effect_phi(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::EffectPhi));
        let mut reduction = Self::propagate_dead_control(this, node);
        if reduction.changed() {
            return reduction;
        }
        let merge = NodeProperties::get_control_input(node, 0);
        rt::dcheck!(
            matches!(Node::opcode(merge), IrOpcodeValue::Merge) || matches!(Node::opcode(merge), IrOpcodeValue::Loop)
        );
        let input_count = Operator::effect_input_count(Node::op(node));
        for i in 0..input_count {
            let effect = NodeProperties::get_effect_input(node, i);
            if matches!(Node::opcode(effect), IrOpcodeValue::Unreachable) {
                // If Unreachable hits an effect phi, we can re-connect the effect chain
                // to the graph end and delete the corresponding inputs from the merge and
                // phi nodes.
                let control = NodeProperties::get_control_input(merge, i);
                let throw_node = TFGraph::new_node_with_2_nodes(
                    (*this).graph,
                    CommonOperatorBuilder::throw((*this).common),
                    effect,
                    control,
                );
                AdvancedReducer::merge_control_to_end(
                    this as *mut AdvancedReducer,
                    (*this).graph,
                    (*this).common,
                    throw_node,
                );
                NodeProperties::replace_effect_input(node, (*this).dead, i);
                NodeProperties::replace_control_input(merge, (*this).dead, i);
                AdvancedReducer::revisit(this as *mut AdvancedReducer, merge);
                reduction = Reducer::changed(node);
            }
        }
        reduction
    }

    pub unsafe fn reduce_pure_node(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(0 == Operator::effect_input_count(Node::op(node)));
        if matches!(Node::opcode(node), IrOpcodeValue::DeadValue) {
            return Reducer::no_change();
        }
        let input = find_dead_input(node);
        if !input.is_null() {
            return AdvancedReducer::replace(Self::dead_value(this, input, MachineRepresentation::None));
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_unreachable_or_if_exception(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(
            matches!(Node::opcode(node), IrOpcodeValue::Unreachable)
                || matches!(Node::opcode(node), IrOpcodeValue::IfException)
        );
        let reduction = Self::propagate_dead_control(this, node);
        if reduction.changed() {
            return reduction;
        }
        let effect = NodeProperties::get_effect_input(node, 0);
        if matches!(Node::opcode(effect), IrOpcodeValue::Dead) {
            return AdvancedReducer::replace(effect);
        }
        if matches!(Node::opcode(effect), IrOpcodeValue::Unreachable) {
            return AdvancedReducer::replace(effect);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_effect_node(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(1 == Operator::effect_input_count(Node::op(node)));
        let effect = NodeProperties::get_effect_input(node, 0);
        if matches!(Node::opcode(effect), IrOpcodeValue::Dead) {
            return AdvancedReducer::replace(effect);
        }
        let input = find_dead_input(node);
        if !input.is_null() {
            if matches!(Node::opcode(effect), IrOpcodeValue::Unreachable) {
                AdvancedReducer::relax_effects_and_controls(this as *mut AdvancedReducer, node);
                return AdvancedReducer::replace(Self::dead_value(this, input, MachineRepresentation::None));
            }
            let control: *mut Node = if Operator::control_input_count(Node::op(node)) == 1 {
                NodeProperties::get_control_input(node, 0)
            } else {
                TFGraph::start(Self::graph(this))
            };
            let unreachable = TFGraph::new_node_with_2_nodes(
                Self::graph(this),
                CommonOperatorBuilder::unreachable(Self::common(this)),
                effect,
                control,
            );
            NodeProperties::set_type(unreachable, Type::none());
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                Self::dead_value(this, input, MachineRepresentation::None),
                node,
                control,
            );
            return AdvancedReducer::replace(unreachable);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_deoptimize_or_return_or_terminate_or_tail_call(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(
            matches!(Node::opcode(node), IrOpcodeValue::Deoptimize)
                || matches!(Node::opcode(node), IrOpcodeValue::Return)
                || matches!(Node::opcode(node), IrOpcodeValue::Terminate)
                || matches!(Node::opcode(node), IrOpcodeValue::TailCall)
        );
        let reduction = Self::propagate_dead_control(this, node);
        if reduction.changed() {
            return reduction;
        }
        // Terminate nodes are not part of actual control flow, so they should never
        // be replaced with Throw.
        if !matches!(Node::opcode(node), IrOpcodeValue::Terminate) && !find_dead_input(node).is_null() {
            let mut effect = NodeProperties::get_effect_input(node, 0);
            let control = NodeProperties::get_control_input(node, 0);
            if !matches!(Node::opcode(effect), IrOpcodeValue::Unreachable) {
                effect = TFGraph::new_node_with_2_nodes(
                    Self::graph(this),
                    CommonOperatorBuilder::unreachable(Self::common(this)),
                    effect,
                    control,
                );
                NodeProperties::set_type(effect, Type::none());
            }
            Node::trim_input_count(node, 2);
            Node::replace_input(node, 0, effect);
            Node::replace_input(node, 1, control);
            NodeProperties::change_op(node, CommonOperatorBuilder::throw(Self::common(this)));
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_loop_exit(this: *mut Self, node: *mut Node) -> Reduction {
        let control = NodeProperties::get_control_input(node, 0);
        let loop_ = NodeProperties::get_control_input(node, 1);
        if matches!(Node::opcode(control), IrOpcodeValue::Dead) || matches!(Node::opcode(loop_), IrOpcodeValue::Dead) {
            return Self::remove_loop_exit(this, node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_branch_or_switch(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(
            matches!(Node::opcode(node), IrOpcodeValue::Branch) || matches!(Node::opcode(node), IrOpcodeValue::Switch)
        );
        let reduction = Self::propagate_dead_control(this, node);
        if reduction.changed() {
            return reduction;
        }
        let condition = NodeProperties::get_value_input(node, 0);
        if matches!(Node::opcode(condition), IrOpcodeValue::DeadValue) {
            // Branches or switches on {DeadValue} must originate from unreachable code
            // and cannot matter. Due to schedule freedom between the effect and the
            // control chain, they might still appear in reachable code. Remove them by
            // always choosing the first projection.
            let projection_cnt = Operator::control_output_count(Node::op(node)) as usize;
            let projections = Zone::allocate_array::<*mut Node>((*this).zone, projection_cnt);
            NodeProperties::collect_control_projections(node, projections, projection_cnt);
            AdvancedReducer::replace_with_replacement(
                this as *mut AdvancedReducer,
                *projections.add(0),
                NodeProperties::get_control_input(node, 0),
            );
            return AdvancedReducer::replace(Self::dead(this));
        }
        Reducer::no_change()
    }

    pub unsafe fn trim_merge_or_phi(this: *mut Self, node: *mut Node, size: i32) {
        let op = CommonOperatorBuilder::resize_merge_or_phi(Self::common(this), Node::op(node), size);
        Node::trim_input_count(node, OperatorProperties::get_total_input_count(op));
        NodeProperties::change_op(node, op);
    }

    pub unsafe fn dead_value(this: *mut Self, mut node: *mut Node, rep: MachineRepresentation) -> *mut Node {
        if matches!(Node::opcode(node), IrOpcodeValue::DeadValue) {
            if rep == dead_value_representation_of(Node::op(node)) {
                return node;
            }
            node = NodeProperties::get_value_input(node, 0);
        }
        let dead_value = TFGraph::new_node_with_node(
            Self::graph(this),
            CommonOperatorBuilder::dead_value(Self::common(this), rep, 1),
            node,
        );
        NodeProperties::set_type(dead_value, Type::none());
        dead_value
    }
}
