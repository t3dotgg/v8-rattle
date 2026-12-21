// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/branch-elimination.cc, src/compiler/branch-elimination.h

use std::ptr;
use crate::src::base::logging::unreachable;
use crate::src::base::small_vector::SmallVector;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::common_operator::{
    BranchSemantics, CommonOperatorBuilder, branch_parameters_of, deoptimize_parameters_of,
};
use crate::src::compiler::control_path_state::{AdvancedReducerWithControlPathState, ControlPathState, New, NodeUniqueness};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::Int32Matcher;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::execution::isolate::Isolate;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

/// Represents a condition along with its value in the current control path.
/// Also stores the node that branched on this condition.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCondition {
    pub node: Ptr<Node>,
    pub branch: Ptr<Node>,
    pub is_true: bool,
}

impl BranchCondition {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().node = other.node;
        self.m().branch = other.branch;
        self.m().is_true = other.is_true;
        self.p()
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { node: Ptr::null(), branch: Ptr::null(), is_true: false } }

    #[inline]
    pub unsafe fn with_condition(condition: Ptr<Node>, branch: Ptr<Node>, is_true: bool) -> Self {
        Self { node: condition, branch, is_true }
    }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        self.node == other.node && self.branch == other.branch && self.is_true == other.is_true
    }

    #[inline]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn is_set(&self) -> bool { !self.node.is_null() }
}

rt::forward!(BranchCondition as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchElimination {
    pub base: AdvancedReducerWithControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>,
    pub jsgraph: Ptr<JSGraph>,
    pub dead: Ptr<Node>,
    pub phase: BranchEliminationPhase,
}

rt::derives!(BranchElimination, base: AdvancedReducerWithControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>);

/// TODO(nicohartmann@): Remove {Phase} once all Branch operators have
/// specified semantics.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BranchEliminationPhase {
    EARLY,
    LATE,
}

impl BranchElimination {
    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"BranchElimination".p() }

    #[inline]
    pub unsafe fn update_states_helper(
        &self,
        node: Ptr<Node>,
        prev_conditions: ControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>,
        current_condition: Ptr<Node>,
        current_branch: Ptr<Node>,
        is_true_branch: bool,
        in_new_block: bool,
    ) -> Reduction {
        self.update_states_with_additional_node(
            node,
            prev_conditions,
            current_condition,
            BranchCondition::with_condition(current_condition, current_branch, is_true_branch),
            in_new_block,
        )
    }

    #[inline]
    pub unsafe fn dead(&self) -> Ptr<Node> { self.dead }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationVtable {
    pub destroy: unsafe fn(*mut BranchElimination),
    pub delete: unsafe fn(*mut BranchElimination),
    pub reducer_name: unsafe fn(*const BranchElimination) -> *const i8,
    pub finalize: unsafe fn(*mut BranchElimination),
    pub reduce: unsafe fn(*mut BranchElimination, *mut Node) -> Reduction,
}

impl rt::Destroy for BranchElimination {
    #[inline(always)]
    unsafe fn destroy(this: *mut BranchElimination) { BranchElimination::destroy(&*this) }
}

pub static BRANCH_ELIMINATION_VTABLE: rt::Const<(rt::VTable<BranchEliminationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BranchEliminationVtable {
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

impl BranchElimination {
    pub unsafe fn construct(
        &self,
        editor: Ptr<AdvancedReducerEditor>,
        js_graph: Ptr<JSGraph>,
        zone: Ptr<Zone>,
        phase: BranchEliminationPhase,
    ) {
        *self
            .p()
            .cast::<AdvancedReducerWithControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>>()
            .m() =
            AdvancedReducerWithControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::new(
                editor,
                zone,
                js_graph.graph(),
            );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BRANCH_ELIMINATION_VTABLE));
        self.m().jsgraph = js_graph;
        self.m().dead = js_graph.dead();
        self.m().phase = phase;
    }

    pub unsafe fn destroy(&self) {
        AdvancedReducerWithControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::destroy(
            self,
        );
    }

    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.opcode() {
            IrOpcodeValue::Dead => Reducer::no_change(),
            IrOpcodeValue::DeoptimizeIf | IrOpcodeValue::DeoptimizeUnless => self.reduce_deoptimize_conditional(node),
            IrOpcodeValue::Merge => self.reduce_merge(node),
            IrOpcodeValue::Loop => self.reduce_loop(node),
            IrOpcodeValue::Branch => self.reduce_branch(node),
            IrOpcodeValue::IfFalse => self.reduce_if(node, false),
            IrOpcodeValue::IfTrue => self.reduce_if(node, true),
            IrOpcodeValue::TrapIf | IrOpcodeValue::TrapUnless => self.reduce_trap_conditional(node),
            IrOpcodeValue::Start => self.reduce_start(node),
            _ => {
                if node.op().control_output_count() > 0 {
                    self.reduce_other_control(node)
                } else {
                    Reducer::no_change()
                }
            }
        }
    }

    pub unsafe fn simplify_branch_condition(&self, branch: Ptr<Node>) {
        // Try to use a phi as a branch condition if the control flow from the branch
        // is known from previous branches. For example, in the graph below, the
        // control flow of the second_branch is predictable because the first_branch
        // use the same branch condition. In such case, create a new phi with constant
        // inputs and let the second branch use the phi as its branch condition. From
        // this transformation, more branch folding opportunities would be exposed to
        // later passes through branch cloning in Turboshaft's
        // BranchEliminationReducer.
        //
        // condition                             condition
        //    |   \                                   |
        //    |  first_branch                        first_branch
        //    |   /          \                       /          \
        //    |  /            \                     /            \
        //    |first_true  first_false           first_true  first_false
        //    |  \           /                      \           /
        //    |   \         /                        \         /
        //    |  first_merge           ==>          first_merge
        //    |       |                              /    |
        //   second_branch                    1  0  /     |
        //    /          \                     \ | /      |
        //   /            \                     phi       |
        // second_true  second_false              \       |
        //                                      second_branch
        //                                      /          \
        //                                     /            \
        //                                   second_true  second_false
        //

        let phase = self.phase;
        let semantics_of = move |branch: Ptr<Node>| -> BranchSemantics {
            let mut semantics = BranchSemantics::Unspecified;
            if matches!(branch.opcode(), IrOpcodeValue::Branch) {
                semantics = branch_parameters_of(branch.op()).semantics();
            }
            if matches!(semantics, BranchSemantics::Unspecified) {
                semantics = if matches!(phase, BranchEliminationPhase::EARLY) {
                    BranchSemantics::JS
                } else {
                    BranchSemantics::Machine
                };
            }
            semantics
        };
        rt::dcheck!(matches!(branch.opcode(), IrOpcodeValue::Branch));
        let mut merge = NodeProperties::get_control_input(branch, 0);
        if !matches!(merge.opcode(), IrOpcodeValue::Merge) {
            return;
        }
        let condition = branch.input_at(0);
        let mut semantics: BranchSemantics = semantics_of(branch);
        let graph = self.jsgraph().graph();
        rt::object!(SmallVector<Ptr<Node>, 2>, phi_inputs = <SmallVector<Ptr<Node>, 2>>::construct());
        let inputs = merge.inputs();
        let input_count = inputs.count();
        let mut i: i32 = 0;
        while i != input_count {
            let input = inputs.index(i);
            let from_input = self.get_state(input);
            let branch_condition = from_input.lookup_state(condition);
            if !branch_condition.is_set() {
                return;
            }
            if semantics_of(branch_condition.branch) != semantics {
                return;
            }
            let condition_value = branch_condition.is_true;
            if matches!(semantics, BranchSemantics::JS) {
                phi_inputs.emplace_back_node(Ptr::to(&mut self.jsgraph().boolean_constant(condition_value)));
            } else {
                rt::dcheck!(matches!(semantics, BranchSemantics::Machine));
                phi_inputs.emplace_back(Ptr::to(&mut if condition_value {
                    graph.new_node_2(self.jsgraph().common().int32_constant(1))
                } else {
                    graph.new_node_2(self.jsgraph().common().int32_constant(0))
                }));
            }
            i = i.wrapping_add(1);
        }
        phi_inputs.emplace_back(merge.p());
        let new_phi = graph.new_node_with_input_count(
            self.common().phi(
                if matches!(semantics, BranchSemantics::JS) {
                    MachineRepresentation::Tagged
                } else {
                    MachineRepresentation::Word32
                },
                input_count,
            ),
            input_count.wrapping_add(1),
            phi_inputs.at_mut(0),
            false,
        );
        // Replace the branch condition with the new phi.
        NodeProperties::replace_value_input(branch, new_phi, 0);
    }

    pub unsafe fn try_eliminate_branch_with_phi_condition(
        &self,
        branch: Ptr<Node>,
        phi: Ptr<Node>,
        merge: Ptr<Node>,
    ) -> bool {
        // If the condition of the branch comes from two constant values,
        // then try to merge the branches successors into its predecessors,
        // and eliminate the (branch, phi, merge) nodes.
        //
        //  pred0   pred1
        //     \    /
        //      merge             0   1
        //       |  \___________  |  /
        //       |              \ | /              pred0     pred1
        //       |               phi                 |         |
        //       |   _____________/        =>        |         |
        //       |  /                                |         |
        //      branch                             succ0     succ1
        //      /    \
        //   false   true
        //     |      |
        //   succ0  succ1
        //

        rt::dcheck!(matches!(branch.opcode(), IrOpcodeValue::Branch));
        rt::dcheck!(matches!(phi.opcode(), IrOpcodeValue::Phi));
        rt::dcheck!(matches!(merge.opcode(), IrOpcodeValue::Merge));
        rt::dcheck!(NodeProperties::get_control_input(branch, 0) == merge);
        if !phi.owned_by(branch) {
            return false;
        }
        if phi.input_count() != 3 {
            return false;
        }
        if phi.input_at(2) != merge {
            return false;
        }
        if merge.use_count() != 2 {
            return false;
        }
        let phi_inputs = phi.inputs();
        let first_value = phi_inputs.index(0);
        let second_value = phi_inputs.index(1);
        if !matches!(first_value.opcode(), IrOpcodeValue::Int32Constant)
            || !matches!(second_value.opcode(), IrOpcodeValue::Int32Constant)
        {
            return false;
        }
        let merge_inputs = merge.inputs();
        let predecessor0 = merge_inputs.index(0);
        let predecessor1 = merge_inputs.index(1);
        rt::dcheck!(branch.op().control_output_count() == 2);
        let projections = self.zone().allocate_array::<Ptr<Node>>(2);
        NodeProperties::collect_control_projections(branch, projections, 2);
        let branch_true = *projections.add(0);
        let branch_false = *projections.add(1);
        rt::dcheck!(matches!(branch_true.opcode(), IrOpcodeValue::IfTrue));
        rt::dcheck!(matches!(branch_false.opcode(), IrOpcodeValue::IfFalse));
        // The input values of phi should be true(1) and false(0).
        let mfirst_value = Int32Matcher::new(first_value);
        let msecond_value = Int32Matcher::new(second_value);
        let predecessor_true: Ptr<Node>;
        let predecessor_false: Ptr<Node>;
        if mfirst_value.is(Ptr::to(&mut 1)) && msecond_value.is(Ptr::to(&mut 0)) {
            predecessor_true = predecessor0;
            predecessor_false = predecessor1;
        } else if mfirst_value.is(Ptr::to(&mut 0)) && msecond_value.is(Ptr::to(&mut 1)) {
            predecessor_true = predecessor1;
            predecessor_false = predecessor0;
        } else {
            return false;
        }
        // Merge the branches successors into its predecessors.
        let range = branch_true.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let edge = begin.deref();
            edge.update_to(predecessor_true);
            begin.inc();
        }
        let range_2 = branch_false.use_edges();
        let begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.ne(end_2) {
            let edge = begin_2.deref();
            edge.update_to(predecessor_false);
            begin_2.inc();
        }
        branch_true.kill();
        branch_false.kill();
        branch.kill();
        phi.kill();
        merge.kill();
        true
    }

    pub unsafe fn reduce_branch(&self, node: Ptr<Node>) -> Reduction {
        let condition = node.input_at(0);
        let control_input = NodeProperties::get_control_input(node, 0);
        if !self.is_reduced(control_input) {
            return Reducer::no_change();
        }
        let from_input = self.get_state(control_input);
        // If we know the condition we can discard the branch.
        let branch_condition = from_input.lookup_state(condition);
        if branch_condition.is_set() {
            let condition_value = branch_condition.is_true;
            let range = node.uses();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let use_ = begin.deref();
                match use_.opcode() {
                    IrOpcodeValue::IfTrue => {
                        self.replace_with_replacement(use_, if condition_value { control_input } else { self.dead() });
                    }
                    IrOpcodeValue::IfFalse => {
                        self.replace_with_replacement(use_, if condition_value { self.dead() } else { control_input });
                    }
                    _ => {
                        unreachable!();
                    }
                }
                begin.inc();
            }
            return AdvancedReducer::replace(self.dead());
        }
        self.simplify_branch_condition(node);
        // Try to reduce the pattern that branch condition comes from phi node.
        if matches!(condition.opcode(), IrOpcodeValue::Phi) && matches!(control_input.opcode(), IrOpcodeValue::Merge) {
            if self.try_eliminate_branch_with_phi_condition(node, condition, control_input) {
                return AdvancedReducer::replace(self.dead());
            }
        }
        // Trigger revisits of the IfTrue/IfFalse projections, since they depend on
        // the branch condition.
        let range = node.uses();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            self.revisit(use_);
            begin.inc();
        }
        self.take_states_from_first_control(node)
    }

    pub unsafe fn reduce_trap_conditional(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::TrapIf) || matches!(node.opcode(), IrOpcodeValue::TrapUnless)
        );
        let trapping_condition = matches!(node.opcode(), IrOpcodeValue::TrapIf);
        let condition = node.input_at(0);
        let control_input = NodeProperties::get_control_input(node, 0);
        // If we do not know anything about the predecessor, do not propagate just
        // yet because we will have to recompute anyway once we compute the
        // predecessor.
        if !self.is_reduced(control_input) {
            return Reducer::no_change();
        }
        let from_input = self.get_state(control_input);
        let branch_condition = from_input.lookup_state(condition);
        if branch_condition.is_set() {
            let condition_value = branch_condition.is_true;
            if condition_value == trapping_condition {
                // This will always trap. Mark its outputs as dead and connect it to
                // graph()->end().
                self.replace_with_value(node, self.dead(), self.dead(), self.dead());
                let control = self.graph().new_node_with_2_nodes(self.common().throw(), node, node);
                self.merge_control_to_end(self.graph(), self.common(), control);
                return Reducer::changed(node);
            } else {
                // This will not trap, remove it by relaxing effect/control.
                self.relax_effects_and_controls(node);
                let control = NodeProperties::get_control_input(node, 0);
                node.kill();
                // Irrelevant argument
                return AdvancedReducer::replace(control);
            }
        }
        self.update_states_helper(node, from_input, condition, node, !trapping_condition, false)
    }

    pub unsafe fn reduce_deoptimize_conditional(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::DeoptimizeIf)
                || matches!(node.opcode(), IrOpcodeValue::DeoptimizeUnless)
        );
        let condition_is_true = matches!(node.opcode(), IrOpcodeValue::DeoptimizeUnless);
        let p = *deoptimize_parameters_of(node.op());
        let condition = NodeProperties::get_value_input(node, 0);
        let frame_state = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut control = NodeProperties::get_control_input(node, 0);
        // If we do not know anything about the predecessor, do not propagate just
        // yet because we will have to recompute anyway once we compute the
        // predecessor.
        if !self.is_reduced(control) {
            return Reducer::no_change();
        }
        let conditions = self.get_state(control);
        let branch_condition = conditions.lookup_state(condition);
        if branch_condition.is_set() {
            // If we know the condition we can discard the branch.
            let condition_value = branch_condition.is_true;
            if condition_is_true == condition_value {
                // We don't update the conditions here, because we're replacing {node}
                // with the {control} node that already contains the right information.
                self.replace_with_value(node, self.dead(), effect, control);
            } else {
                control = self.graph().new_node_with_3_nodes(
                    self.common().deoptimize(p.reason(), p.feedback()),
                    frame_state,
                    effect,
                    control,
                );
                self.merge_control_to_end(self.graph(), self.common(), control);
            }
            return AdvancedReducer::replace(self.dead());
        }
        self.update_states_helper(node, conditions, condition, node, condition_is_true, false)
    }

    pub unsafe fn reduce_if(&self, node: Ptr<Node>, is_true_branch: bool) -> Reduction {
        // Add the condition to the list arriving from the input branch.
        let branch = NodeProperties::get_control_input(node, 0);
        let from_branch = self.get_state(branch);
        // If we do not know anything about the predecessor, do not propagate just
        // yet because we will have to recompute anyway once we compute the
        // predecessor.
        if !self.is_reduced(branch) {
            return Reducer::no_change();
        }
        let condition = branch.input_at(0);
        self.update_states_helper(node, from_branch, condition, branch, is_true_branch, true)
    }

    pub unsafe fn reduce_loop(&self, node: Ptr<Node>) -> Reduction {
        // Here we rely on having only reducible loops:
        // The loop entry edge always dominates the header, so we can just use
        // the information from the loop entry edge.
        self.take_states_from_first_control(node)
    }

    pub unsafe fn reduce_merge(&self, node: Ptr<Node>) -> Reduction {
        // Shortcut for the case when we do not know anything about some
        // input.
        let inputs = node.inputs();
        let begin = inputs.begin();
        let end = inputs.end();
        while begin.ne(end) {
            let input = begin.deref();
            if !self.is_reduced(input) {
                return Reducer::no_change();
            }
            begin.inc();
        }
        let input_it = inputs.begin();
        rt::dcheck!(inputs.count() > 0);
        let conditions = self.get_state(input_it.deref());
        input_it.inc();
        // Merge the first input's conditions with the conditions from the other
        // inputs.
        let input_end = inputs.end();
        while input_it.ne(input_end) {
            // Change the current condition block list to a longest common tail of this
            // condition list and the other list. (The common tail should correspond to
            // the list from the common dominator.)
            conditions.reset_to_common_ancestor(self.get_state(input_it.deref()));
            input_it.inc();
        }
        self.update_states(node, conditions)
    }

    pub unsafe fn reduce_start(&self, node: Ptr<Node>) -> Reduction {
        self.update_states(
            node,
            ControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::new(self.zone()),
        )
    }

    // DCHECK_EQ(1, node->op()->control_input_count());
    pub unsafe fn reduce_other_control(&self, node: Ptr<Node>) -> Reduction {
        self.take_states_from_first_control(node)
    }

    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.jsgraph().graph() }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.jsgraph().isolate() }

    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.jsgraph().common() }
}
