// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/dead-code-elimination.cc, src/compiler/dead-code-elimination.h

use std::ptr;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, dead_value_representation_of, phi_representation_of};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::NodeVector;
use rt::{Place as _, Ptr, Text as _};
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
    pub graph: Ptr<TFGraph>,
    pub common: Ptr<CommonOperatorBuilder>,
    pub dead: Ptr<Node>,
    pub zone: Ptr<Zone>,
}

rt::derives!(DeadCodeElimination, base: AdvancedReducer);

impl DeadCodeElimination {
    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"DeadCodeElimination".p() }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.graph }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.common }

    #[inline]
    pub unsafe fn dead(&self) -> Ptr<Node> { self.dead }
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

impl DeadCodeElimination {
    pub unsafe fn construct(
        &self,
        editor: Ptr<AdvancedReducerEditor>,
        graph: Ptr<TFGraph>,
        common: Ptr<CommonOperatorBuilder>,
        temp_zone: Ptr<Zone>,
    ) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(DEAD_CODE_ELIMINATION_VTABLE));
        self.m().graph = graph;
        self.m().common = common;
        self.m().dead = graph.new_node_2(common.dead());
        self.m().zone = temp_zone;
        NodeProperties::set_type(self.dead, Type::none());
    }
}

/// True if we can guarantee that {node} will never actually produce a value or
/// effect.
pub unsafe fn no_return(node: Ptr<Node>) -> bool {
    matches!(node.opcode(), IrOpcodeValue::Dead)
        || matches!(node.opcode(), IrOpcodeValue::Unreachable)
        || matches!(node.opcode(), IrOpcodeValue::DeadValue)
        || NodeProperties::get_type_or_any(node).is_none()
}

pub unsafe fn find_dead_input(node: Ptr<Node>) -> Ptr<Node> {
    let range = node.inputs();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let input = begin.deref();
        if no_return(input) {
            return input;
        }
        begin.inc();
    }
    Ptr::null()
}

impl DeadCodeElimination {
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.opcode() {
            IrOpcodeValue::End => self.reduce_end(node),
            IrOpcodeValue::Loop | IrOpcodeValue::Merge => self.reduce_loop_or_merge(node),
            IrOpcodeValue::LoopExit => self.reduce_loop_exit(node),
            IrOpcodeValue::Unreachable | IrOpcodeValue::IfException => self.reduce_unreachable_or_if_exception(node),
            IrOpcodeValue::Phi => self.reduce_phi(node),
            IrOpcodeValue::EffectPhi => self.reduce_effect_phi(node),
            IrOpcodeValue::Deoptimize | IrOpcodeValue::Return | IrOpcodeValue::Terminate | IrOpcodeValue::TailCall => {
                self.reduce_deoptimize_or_return_or_terminate_or_tail_call(node)
            }
            IrOpcodeValue::Throw => self.propagate_dead_control(node),
            IrOpcodeValue::Branch | IrOpcodeValue::Switch => self.reduce_branch_or_switch(node),
            _ => self.reduce_node(node),
        }
    }

    pub unsafe fn propagate_dead_control(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(1 == node.op().control_input_count());
        let control = NodeProperties::get_control_input(node, 0);
        if matches!(control.opcode(), IrOpcodeValue::Dead) {
            return AdvancedReducer::replace(control);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_end(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::End));
        let inputs = node.inputs();
        rt::dcheck!(1 <= inputs.count());
        let mut live_input_count: i32 = 0;
        for i in 0..inputs.count() {
            let input = inputs.index(i);
            // Skip dead inputs.
            if matches!(input.opcode(), IrOpcodeValue::Dead) {
                continue;
            }
            // Compact live inputs.
            if i != live_input_count {
                node.replace_input(live_input_count, input);
            }
            live_input_count = live_input_count.wrapping_add(1);
        }
        if live_input_count == 0 {
            return AdvancedReducer::replace(self.dead());
        } else if live_input_count < inputs.count() {
            node.trim_input_count(live_input_count);
            NodeProperties::change_op(node, self.common().end(live_input_count as usize));
            return Reducer::changed(node);
        }
        rt::dcheck!(inputs.count() == live_input_count);
        Reducer::no_change()
    }

    pub unsafe fn reduce_loop_or_merge(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(IrOpcode::is_merge_opcode(node.opcode()));
        let inputs = node.inputs();
        rt::dcheck!(1 <= inputs.count());
        // Count the number of live inputs to {node} and compact them on the fly, also
        // compacting the inputs of the associated {Phi} and {effect_phi} uses at the
        // same time.  We consider {Loop}s dead even if only the first control input
        // is dead.
        let mut live_input_count: i32 = 0;
        if !matches!(node.opcode(), IrOpcodeValue::Loop) || !matches!(node.input_at(0).opcode(), IrOpcodeValue::Dead) {
            for i in 0..inputs.count() {
                let input = inputs.index(i);
                // Skip dead inputs.
                if matches!(input.opcode(), IrOpcodeValue::Dead) {
                    continue;
                }
                // Compact live inputs.
                if live_input_count != i {
                    node.replace_input(live_input_count, input);
                    let range = node.uses();
                    let begin = range.begin();
                    let end = range.end();
                    while begin.ne(end) {
                        let use_ = begin.deref();
                        if NodeProperties::is_phi(use_) {
                            rt::dcheck!(inputs.count().wrapping_add(1) == use_.input_count());
                            use_.replace_input(live_input_count, use_.input_at(i));
                        }
                        begin.inc();
                    }
                }
                live_input_count = live_input_count.wrapping_add(1);
            }
        }
        if live_input_count == 0 {
            return AdvancedReducer::replace(self.dead());
        } else if live_input_count == 1 {
            let loop_exits = NodeVector::new(self.zone);
            // Due to compaction above, the live input is at offset 0.
            let range = node.uses();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let use_ = begin.deref();
                if NodeProperties::is_phi(use_) {
                    self.replace_with_replacement(use_, use_.input_at(0));
                } else if matches!(use_.opcode(), IrOpcodeValue::LoopExit) && use_.input_at(1) == node {
                    // Remember the loop exits so that we can mark their loop input dead.
                    // This has to be done after the use list iteration so that we do
                    // not mutate the use list while it is being iterated.
                    loop_exits.push_back_copy(use_.p());
                } else if matches!(use_.opcode(), IrOpcodeValue::Terminate) {
                    rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Loop));
                    self.replace_with_replacement(use_, self.dead());
                }
                begin.inc();
            }
            for loop_exit in rt::values(loop_exits.begin_mut(), loop_exits.end_mut()) {
                loop_exit.replace_input(1, self.dead());
                self.revisit(loop_exit);
            }
            return AdvancedReducer::replace(node.input_at(0));
        }
        rt::dcheck!(2 <= live_input_count);
        rt::dcheck!(live_input_count <= inputs.count());
        // Trim input count for the {Merge} or {Loop} node.
        if live_input_count < inputs.count() {
            // Trim input counts for all phi uses and revisit them.
            let range = node.uses();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let use_ = begin.deref();
                if NodeProperties::is_phi(use_) {
                    use_.replace_input(live_input_count, node);
                    self.trim_merge_or_phi(use_, live_input_count);
                    self.revisit(use_);
                }
                begin.inc();
            }
            self.trim_merge_or_phi(node, live_input_count);
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn remove_loop_exit(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::LoopExit));
        let range = node.uses();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            if matches!(use_.opcode(), IrOpcodeValue::LoopExitValue)
                || matches!(use_.opcode(), IrOpcodeValue::LoopExitEffect)
            {
                self.replace_with_replacement(use_, use_.input_at(0));
            }
            begin.inc();
        }
        let control = NodeProperties::get_control_input(node, 0);
        self.replace_with_replacement(node, control);
        AdvancedReducer::replace(control)
    }

    pub unsafe fn reduce_node(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(!IrOpcode::is_graph_terminator(node.opcode()));
        let effect_input_count = node.op().effect_input_count();
        let control_input_count = node.op().control_input_count();
        rt::dcheck!(control_input_count <= 1);
        if control_input_count == 1 {
            let reduction = self.propagate_dead_control(node);
            if reduction.changed() {
                return reduction;
            }
        }
        if effect_input_count == 0 && (control_input_count == 0 || node.op().control_output_count() == 0) {
            return self.reduce_pure_node(node);
        }
        if effect_input_count > 0 {
            return self.reduce_effect_node(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_phi(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Phi));
        let reduction = self.propagate_dead_control(node);
        if reduction.changed() {
            return reduction;
        }
        let rep = phi_representation_of(node.op());
        if matches!(rep, MachineRepresentation::None) || NodeProperties::get_type_or_any(node).is_none() {
            return AdvancedReducer::replace(self.dead_value(node, rep));
        }
        let input_count = node.op().value_input_count();
        for i in 0..input_count {
            let input = NodeProperties::get_value_input(node, i);
            if matches!(input.opcode(), IrOpcodeValue::DeadValue) && dead_value_representation_of(input.op()) != rep {
                NodeProperties::replace_value_input(node, self.dead_value(input, rep), i);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_effect_phi(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::EffectPhi));
        let mut reduction = self.propagate_dead_control(node);
        if reduction.changed() {
            return reduction;
        }
        let merge = NodeProperties::get_control_input(node, 0);
        rt::dcheck!(matches!(merge.opcode(), IrOpcodeValue::Merge) || matches!(merge.opcode(), IrOpcodeValue::Loop));
        let input_count = node.op().effect_input_count();
        for i in 0..input_count {
            let effect = NodeProperties::get_effect_input(node, i);
            if matches!(effect.opcode(), IrOpcodeValue::Unreachable) {
                // If Unreachable hits an effect phi, we can re-connect the effect chain
                // to the graph end and delete the corresponding inputs from the merge and
                // phi nodes.
                let control = NodeProperties::get_control_input(merge, i);
                let throw_node = self.graph.new_node_with_2_nodes(self.common.throw(), effect, control);
                self.merge_control_to_end(self.graph, self.common, throw_node);
                NodeProperties::replace_effect_input(node, self.dead, i);
                NodeProperties::replace_control_input(merge, self.dead, i);
                self.revisit(merge);
                reduction = Reducer::changed(node);
            }
        }
        reduction
    }

    pub unsafe fn reduce_pure_node(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(0 == node.op().effect_input_count());
        if matches!(node.opcode(), IrOpcodeValue::DeadValue) {
            return Reducer::no_change();
        }
        let input = find_dead_input(node);
        if !input.is_null() {
            return AdvancedReducer::replace(self.dead_value(input, MachineRepresentation::None));
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_unreachable_or_if_exception(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::Unreachable) || matches!(node.opcode(), IrOpcodeValue::IfException)
        );
        let reduction = self.propagate_dead_control(node);
        if reduction.changed() {
            return reduction;
        }
        let effect = NodeProperties::get_effect_input(node, 0);
        if matches!(effect.opcode(), IrOpcodeValue::Dead) {
            return AdvancedReducer::replace(effect);
        }
        if matches!(effect.opcode(), IrOpcodeValue::Unreachable) {
            return AdvancedReducer::replace(effect);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_effect_node(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(1 == node.op().effect_input_count());
        let effect = NodeProperties::get_effect_input(node, 0);
        if matches!(effect.opcode(), IrOpcodeValue::Dead) {
            return AdvancedReducer::replace(effect);
        }
        let input = find_dead_input(node);
        if !input.is_null() {
            if matches!(effect.opcode(), IrOpcodeValue::Unreachable) {
                self.relax_effects_and_controls(node);
                return AdvancedReducer::replace(self.dead_value(input, MachineRepresentation::None));
            }
            let control: Ptr<Node> = if node.op().control_input_count() == 1 {
                NodeProperties::get_control_input(node, 0)
            } else {
                self.graph().start()
            };
            let unreachable = self.graph().new_node_with_2_nodes(self.common().unreachable(), effect, control);
            NodeProperties::set_type(unreachable, Type::none());
            self.replace_with_value(node, self.dead_value(input, MachineRepresentation::None), node, control);
            return AdvancedReducer::replace(unreachable);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_deoptimize_or_return_or_terminate_or_tail_call(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::Deoptimize)
                || matches!(node.opcode(), IrOpcodeValue::Return)
                || matches!(node.opcode(), IrOpcodeValue::Terminate)
                || matches!(node.opcode(), IrOpcodeValue::TailCall)
        );
        let reduction = self.propagate_dead_control(node);
        if reduction.changed() {
            return reduction;
        }
        // Terminate nodes are not part of actual control flow, so they should never
        // be replaced with Throw.
        if !matches!(node.opcode(), IrOpcodeValue::Terminate) && !find_dead_input(node).is_null() {
            let mut effect = NodeProperties::get_effect_input(node, 0);
            let control = NodeProperties::get_control_input(node, 0);
            if !matches!(effect.opcode(), IrOpcodeValue::Unreachable) {
                effect = self.graph().new_node_with_2_nodes(self.common().unreachable(), effect, control);
                NodeProperties::set_type(effect, Type::none());
            }
            node.trim_input_count(2);
            node.replace_input(0, effect);
            node.replace_input(1, control);
            NodeProperties::change_op(node, self.common().throw());
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_loop_exit(&self, node: Ptr<Node>) -> Reduction {
        let control = NodeProperties::get_control_input(node, 0);
        let loop_ = NodeProperties::get_control_input(node, 1);
        if matches!(control.opcode(), IrOpcodeValue::Dead) || matches!(loop_.opcode(), IrOpcodeValue::Dead) {
            return self.remove_loop_exit(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_branch_or_switch(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Branch) || matches!(node.opcode(), IrOpcodeValue::Switch));
        let reduction = self.propagate_dead_control(node);
        if reduction.changed() {
            return reduction;
        }
        let condition = NodeProperties::get_value_input(node, 0);
        if matches!(condition.opcode(), IrOpcodeValue::DeadValue) {
            // Branches or switches on {DeadValue} must originate from unreachable code
            // and cannot matter. Due to schedule freedom between the effect and the
            // control chain, they might still appear in reachable code. Remove them by
            // always choosing the first projection.
            let projection_cnt = node.op().control_output_count() as usize;
            let projections = self.zone.allocate_array::<Ptr<Node>>(projection_cnt);
            NodeProperties::collect_control_projections(node, projections, projection_cnt);
            self.replace_with_replacement(*projections.add(0), NodeProperties::get_control_input(node, 0));
            return AdvancedReducer::replace(self.dead());
        }
        Reducer::no_change()
    }

    pub unsafe fn trim_merge_or_phi(&self, node: Ptr<Node>, size: i32) {
        let op = self.common().resize_merge_or_phi(node.op(), size);
        node.trim_input_count(OperatorProperties::get_total_input_count(op));
        NodeProperties::change_op(node, op);
    }

    pub unsafe fn dead_value(&self, mut node: Ptr<Node>, rep: MachineRepresentation) -> Ptr<Node> {
        if matches!(node.opcode(), IrOpcodeValue::DeadValue) {
            if rep == dead_value_representation_of(node.op()) {
                return node;
            }
            node = NodeProperties::get_value_input(node, 0);
        }
        let dead_value = self.graph().new_node_with_node(self.common().dead_value(rep, 1), node);
        NodeProperties::set_type(dead_value, Type::none());
        dead_value
    }
}
