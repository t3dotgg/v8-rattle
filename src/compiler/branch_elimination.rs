// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/branch-elimination.cc, src/compiler/branch-elimination.h

use crate::src::base::logging::unreachable;
use crate::src::base::small_vector::SmallVector;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::common_operator::{
    BranchSemantics, CommonOperatorBuilder, DeoptimizeParameters, branch_parameters_of, deoptimize_parameters_of,
};
use crate::src::compiler::control_path_state::{AdvancedReducerWithControlPathState, ControlPathState, NodeUniqueness};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Edge, InputsConstIterator, Node, UseEdgesIterator, UsesConstIterator};
use crate::src::compiler::node_matchers::IntMatcher;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::execution::isolate::Isolate;
use crate::src::zone::zone::Zone;

/// Represents a condition along with its value in the current control path.
/// Also stores the node that branched on this condition.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCondition {
    pub node: *mut Node,
    pub branch: *mut Node,
    pub is_true: bool,
}

pub trait AssignMove: Sized {
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self;
}

impl BranchCondition {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).node = (*p1).node;
        (*this).branch = (*p1).branch;
        (*this).is_true = (*p1).is_true;
        this
    }
}

impl AssignMove for BranchCondition {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { BranchCondition::assign_move(this, p1) }
}

impl BranchCondition {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { node: std::ptr::null_mut::<Node>(), branch: std::ptr::null_mut::<Node>(), is_true: false }
    }

    #[inline]
    pub unsafe fn with_condition(condition: *mut Node, branch: *mut Node, is_true: bool) -> Self {
        Self { node: condition, branch, is_true }
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        (*this).node == (*other).node && (*this).branch == (*other).branch && (*this).is_true == (*other).is_true
    }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool { !Self::eq(this, other) }

    #[inline]
    pub unsafe fn is_set(this: *mut Self) -> bool { !(*this).node.is_null() }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

impl New for BranchCondition {
    #[inline(always)]
    unsafe fn new() -> Self { BranchCondition::new() }
}

pub trait Eq: Sized {
    unsafe fn eq(this: *const Self, other: *const Self) -> bool;
}

impl Eq for BranchCondition {
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool { BranchCondition::eq(this, other) }
}

pub trait Ne: Sized {
    unsafe fn ne(this: *const Self, other: *const Self) -> bool;
}

impl Ne for BranchCondition {
    #[inline(always)]
    unsafe fn ne(this: *const Self, other: *const Self) -> bool { BranchCondition::ne(this, other) }
}

pub trait IsSet: Sized {
    unsafe fn is_set(this: *mut Self) -> bool;
}

impl IsSet for BranchCondition {
    #[inline(always)]
    unsafe fn is_set(this: *mut Self) -> bool { BranchCondition::is_set(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchElimination {
    pub base: AdvancedReducerWithControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>,
    pub jsgraph: *mut JSGraph,
    pub dead: *mut Node,
    pub phase: BranchEliminationPhase,
}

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
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"BranchElimination".as_ptr() }

    #[inline]
    pub unsafe fn update_states_helper(
        this: *mut Self,
        node: *mut Node,
        prev_conditions: ControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>,
        current_condition: *mut Node,
        current_branch: *mut Node,
        is_true_branch: bool,
        in_new_block: bool,
    ) -> Reduction {
        AdvancedReducerWithControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::update_states_with_additional_node(this as *mut AdvancedReducerWithControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>, node, prev_conditions, current_condition, BranchCondition::with_condition(current_condition, current_branch, is_true_branch), in_new_block)
    }

    #[inline]
    pub unsafe fn dead(this: *const Self) -> *mut Node { (*this).dead }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }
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
    unsafe fn destroy(this: *mut BranchElimination) { BranchElimination::destroy(this) }
}

pub static BRANCH_ELIMINATION_VTABLE: rt::Const<(rt::VTable<BranchEliminationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BranchEliminationVtable {
            destroy: BranchElimination::destroy,
            delete: |p0| unsafe {
                BranchElimination::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: BranchElimination::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: BranchElimination::reduce,
        },
    },));

impl BranchElimination {
    pub unsafe fn construct(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        js_graph: *mut JSGraph,
        zone: *mut Zone,
        phase: BranchEliminationPhase,
    ) {
        *(this as *mut AdvancedReducerWithControlPathState<
            BranchCondition,
            { NodeUniqueness::UniqueInstance as u32 },
        >) = AdvancedReducerWithControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::new(
            editor,
            zone,
            MachineGraph::graph(js_graph as *const MachineGraph),
        );
        *(this as *mut *const rt::Table) = &raw const BRANCH_ELIMINATION_VTABLE.0.0.slots as *const rt::Table;
        (*this).jsgraph = js_graph;
        (*this).dead = MachineGraph::dead(js_graph as *mut MachineGraph);
        (*this).phase = phase;
    }

    pub unsafe fn destroy(this: *mut Self) {
        AdvancedReducerWithControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::destroy(
            this as *mut AdvancedReducerWithControlPathState<
                BranchCondition,
                { NodeUniqueness::UniqueInstance as u32 },
            >,
        );
    }

    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcodeValue::Dead => Reducer::no_change(),
            IrOpcodeValue::DeoptimizeIf | IrOpcodeValue::DeoptimizeUnless => {
                Self::reduce_deoptimize_conditional(this, node)
            }
            IrOpcodeValue::Merge => Self::reduce_merge(this, node),
            IrOpcodeValue::Loop => Self::reduce_loop(this, node),
            IrOpcodeValue::Branch => Self::reduce_branch(this, node),
            IrOpcodeValue::IfFalse => Self::reduce_if(this, node, false),
            IrOpcodeValue::IfTrue => Self::reduce_if(this, node, true),
            IrOpcodeValue::TrapIf | IrOpcodeValue::TrapUnless => Self::reduce_trap_conditional(this, node),
            IrOpcodeValue::Start => Self::reduce_start(this, node),
            _ => {
                if Operator::control_output_count(Node::op(node)) > 0 {
                    Self::reduce_other_control(this, node)
                } else {
                    Reducer::no_change()
                }
            }
        }
    }

    pub unsafe fn simplify_branch_condition(this: *mut Self, branch: *mut Node) {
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

        let semantics_of = SimplifyBranchConditionClosure { phase: (*this).phase };
        let mut merge = NodeProperties::get_control_input(branch, 0);
        if !matches!(Node::opcode(merge), IrOpcodeValue::Merge) {
            return;
        }
        let condition = Node::input_at(branch, 0);
        let semantics = SimplifyBranchConditionClosure::call(&raw const semantics_of, branch);
        let graph = MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph);
        rt::object!(SmallVector<*mut Node, 2>, phi_inputs = <SmallVector<*mut Node, 2>>::construct_2());
        let inputs = Node::inputs(merge);
        let input_count = inputs.count();
        let mut i: i32 = 0;
        while i != input_count {
            let input = inputs.index(i);
            let from_input = AdvancedReducerWithControlPathState::<
                BranchCondition,
                { NodeUniqueness::UniqueInstance as u32 },
            >::get_state(
                this as *mut AdvancedReducerWithControlPathState<
                    BranchCondition,
                    { NodeUniqueness::UniqueInstance as u32 },
                >,
                input,
            );
            let mut branch_condition =
                ControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::lookup_state(
                    &raw const from_input,
                    condition,
                );
            if !BranchCondition::is_set(&raw mut branch_condition) {
                return;
            }
            if SimplifyBranchConditionClosure::call(&raw const semantics_of, branch_condition.branch) != semantics {
                return;
            }
            let condition_value = branch_condition.is_true;
            if matches!(semantics, BranchSemantics::JS) {
                <SmallVector<*mut Node, 2>>::emplace_back_node(
                    phi_inputs,
                    &mut JSGraph::boolean_constant(Self::jsgraph(this), condition_value),
                );
            } else {
                <SmallVector<*mut Node, 2>>::emplace_back(
                    phi_inputs,
                    &mut if condition_value {
                        TFGraph::new_node_2(
                            graph,
                            CommonOperatorBuilder::int32_constant(
                                MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                                1,
                            ),
                        )
                    } else {
                        TFGraph::new_node_2(
                            graph,
                            CommonOperatorBuilder::int32_constant(
                                MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                                0,
                            ),
                        )
                    },
                );
            }
            i = i.wrapping_add(1);
        }
        <SmallVector<*mut Node, 2>>::emplace_back(phi_inputs, &raw mut merge);
        let new_phi = TFGraph::new_node_with_input_count(
            graph,
            CommonOperatorBuilder::phi(
                Self::common(this),
                if matches!(semantics, BranchSemantics::JS) {
                    MachineRepresentation::Tagged
                } else {
                    MachineRepresentation::Word32
                },
                input_count,
            ),
            input_count.wrapping_add(1),
            <SmallVector<*mut Node, 2>>::at(phi_inputs, 0),
            false,
        );
        // Replace the branch condition with the new phi.
        NodeProperties::replace_value_input(branch, new_phi, 0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifyBranchConditionClosure {
    pub phase: BranchEliminationPhase,
}

impl SimplifyBranchConditionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, branch: *mut Node) -> BranchSemantics {
        let mut semantics = BranchSemantics::Unspecified;
        if matches!(Node::opcode(branch), IrOpcodeValue::Branch) {
            semantics = (*branch_parameters_of(Node::op(branch))).semantics();
        }
        if matches!(semantics, BranchSemantics::Unspecified) {
            semantics = if matches!((*this).phase, BranchEliminationPhase::EARLY) {
                BranchSemantics::JS
            } else {
                BranchSemantics::Machine
            };
        }
        semantics
    }
}

impl BranchElimination {
    pub unsafe fn try_eliminate_branch_with_phi_condition(
        this: *mut Self,
        branch: *mut Node,
        phi: *mut Node,
        merge: *mut Node,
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

        if !Node::owned_by(phi, branch) {
            return false;
        }
        if Node::input_count(phi) != 3 {
            return false;
        }
        if Node::input_at(phi, 2) != merge {
            return false;
        }
        if Node::use_count(merge) != 2 {
            return false;
        }
        let phi_inputs = Node::inputs(phi);
        let first_value = phi_inputs.index(0);
        let second_value = phi_inputs.index(1);
        if !matches!(Node::opcode(first_value), IrOpcodeValue::Int32Constant)
            || !matches!(Node::opcode(second_value), IrOpcodeValue::Int32Constant)
        {
            return false;
        }
        let merge_inputs = Node::inputs(merge);
        let predecessor0 = merge_inputs.index(0);
        let predecessor1 = merge_inputs.index(1);
        let projections = Zone::allocate_array::<*mut Node>(
            AdvancedReducerWithControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::zone(
                this as *mut AdvancedReducerWithControlPathState<
                    BranchCondition,
                    { NodeUniqueness::UniqueInstance as u32 },
                >,
            ),
            2,
        );
        NodeProperties::collect_control_projections(branch, projections, 2);
        let branch_true = *projections.add(0);
        let branch_false = *projections.add(1);
        // The input values of phi should be true(1) and false(0).
        let mfirst_value = IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::new(first_value);
        let msecond_value = IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::new(second_value);
        let predecessor_true: *mut Node;
        let predecessor_false: *mut Node;
        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(&raw const mfirst_value, &1)
            && IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(&raw const msecond_value, &0)
        {
            predecessor_true = predecessor0;
            predecessor_false = predecessor1;
        } else if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(&raw const mfirst_value, &0)
            && IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(&raw const msecond_value, &1)
        {
            predecessor_true = predecessor1;
            predecessor_false = predecessor0;
        } else {
            return false;
        }
        // Merge the branches successors into its predecessors.
        let range = Node::use_edges(branch_true);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let mut edge = begin.deref();
            Edge::update_to(&raw mut edge, predecessor_true);
            UseEdgesIterator::inc(&raw mut begin);
        }
        let range_2 = Node::use_edges(branch_false);
        let mut begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.ne(end_2) {
            let mut edge = begin_2.deref();
            Edge::update_to(&raw mut edge, predecessor_false);
            UseEdgesIterator::inc(&raw mut begin_2);
        }
        Node::kill(branch_true);
        Node::kill(branch_false);
        Node::kill(branch);
        Node::kill(phi);
        Node::kill(merge);
        true
    }

    pub unsafe fn reduce_branch(this: *mut Self, node: *mut Node) -> Reduction {
        let condition = Node::input_at(node, 0);
        let control_input = NodeProperties::get_control_input(node, 0);
        if !AdvancedReducerWithControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::is_reduced(this as *mut AdvancedReducerWithControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>, control_input) {
            return Reducer::no_change();
        }
        let from_input = AdvancedReducerWithControlPathState::<
            BranchCondition,
            { NodeUniqueness::UniqueInstance as u32 },
        >::get_state(
            this as *mut AdvancedReducerWithControlPathState<
                BranchCondition,
                { NodeUniqueness::UniqueInstance as u32 },
            >,
            control_input,
        );
        // If we know the condition we can discard the branch.
        let mut branch_condition =
            ControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::lookup_state(
                &raw const from_input,
                condition,
            );
        if BranchCondition::is_set(&raw mut branch_condition) {
            let condition_value = branch_condition.is_true;
            let range = Node::uses(node);
            let mut begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let use_ = begin.deref();
                match Node::opcode(use_) {
                    IrOpcodeValue::IfTrue => {
                        AdvancedReducer::replace_with_replacement(
                            this as *mut AdvancedReducer,
                            use_,
                            if condition_value { control_input } else { Self::dead(this) },
                        );
                    }
                    IrOpcodeValue::IfFalse => {
                        AdvancedReducer::replace_with_replacement(
                            this as *mut AdvancedReducer,
                            use_,
                            if condition_value { Self::dead(this) } else { control_input },
                        );
                    }
                    _ => {
                        unreachable!();
                    }
                }
                UsesConstIterator::inc(&raw mut begin);
            }
            return AdvancedReducer::replace(Self::dead(this));
        }
        Self::simplify_branch_condition(this, node);
        // Try to reduce the pattern that branch condition comes from phi node.
        if matches!(Node::opcode(condition), IrOpcodeValue::Phi)
            && matches!(Node::opcode(control_input), IrOpcodeValue::Merge)
        {
            if Self::try_eliminate_branch_with_phi_condition(this, node, condition, control_input) {
                return AdvancedReducer::replace(Self::dead(this));
            }
        }
        // Trigger revisits of the IfTrue/IfFalse projections, since they depend on
        // the branch condition.
        let range = Node::uses(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            AdvancedReducer::revisit(this as *mut AdvancedReducer, use_);
            UsesConstIterator::inc(&raw mut begin);
        }
        AdvancedReducerWithControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::take_states_from_first_control(this as *mut AdvancedReducerWithControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>, node)
    }

    pub unsafe fn reduce_trap_conditional(this: *mut Self, node: *mut Node) -> Reduction {
        let trapping_condition = matches!(Node::opcode(node), IrOpcodeValue::TrapIf);
        let condition = Node::input_at(node, 0);
        let control_input = NodeProperties::get_control_input(node, 0);
        // If we do not know anything about the predecessor, do not propagate just
        // yet because we will have to recompute anyway once we compute the
        // predecessor.
        if !AdvancedReducerWithControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::is_reduced(this as *mut AdvancedReducerWithControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>, control_input) {
            return Reducer::no_change();
        }
        let from_input = AdvancedReducerWithControlPathState::<
            BranchCondition,
            { NodeUniqueness::UniqueInstance as u32 },
        >::get_state(
            this as *mut AdvancedReducerWithControlPathState<
                BranchCondition,
                { NodeUniqueness::UniqueInstance as u32 },
            >,
            control_input,
        );
        let mut branch_condition =
            ControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::lookup_state(
                &raw const from_input,
                condition,
            );
        if BranchCondition::is_set(&raw mut branch_condition) {
            let condition_value = branch_condition.is_true;
            if condition_value == trapping_condition {
                // This will always trap. Mark its outputs as dead and connect it to
                // graph()->end().
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    Self::dead(this),
                    Self::dead(this),
                    Self::dead(this),
                );
                let control = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::throw(Self::common(this)),
                    node,
                    node,
                );
                AdvancedReducer::merge_control_to_end(
                    this as *mut AdvancedReducer,
                    Self::graph(this),
                    Self::common(this),
                    control,
                );
                return Reducer::changed(node);
            } else {
                // This will not trap, remove it by relaxing effect/control.
                AdvancedReducer::relax_effects_and_controls(this as *mut AdvancedReducer, node);
                let control = NodeProperties::get_control_input(node, 0);
                Node::kill(node);
                // Irrelevant argument
                return AdvancedReducer::replace(control);
            }
        }
        Self::update_states_helper(this, node, from_input, condition, node, !trapping_condition, false)
    }

    pub unsafe fn reduce_deoptimize_conditional(this: *mut Self, node: *mut Node) -> Reduction {
        let condition_is_true = matches!(Node::opcode(node), IrOpcodeValue::DeoptimizeUnless);
        let p = *deoptimize_parameters_of(Node::op(node));
        let condition = NodeProperties::get_value_input(node, 0);
        let frame_state = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut control = NodeProperties::get_control_input(node, 0);
        // If we do not know anything about the predecessor, do not propagate just
        // yet because we will have to recompute anyway once we compute the
        // predecessor.
        if !AdvancedReducerWithControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::is_reduced(this as *mut AdvancedReducerWithControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>, control) {
            return Reducer::no_change();
        }
        let conditions = AdvancedReducerWithControlPathState::<
            BranchCondition,
            { NodeUniqueness::UniqueInstance as u32 },
        >::get_state(
            this as *mut AdvancedReducerWithControlPathState<
                BranchCondition,
                { NodeUniqueness::UniqueInstance as u32 },
            >,
            control,
        );
        let mut branch_condition =
            ControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::lookup_state(
                &raw const conditions,
                condition,
            );
        if BranchCondition::is_set(&raw mut branch_condition) {
            // If we know the condition we can discard the branch.
            let condition_value = branch_condition.is_true;
            if condition_is_true == condition_value {
                // We don't update the conditions here, because we're replacing {node}
                // with the {control} node that already contains the right information.
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    Self::dead(this),
                    effect,
                    control,
                );
            } else {
                control = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    CommonOperatorBuilder::deoptimize(
                        Self::common(this),
                        DeoptimizeParameters::reason(&raw const p),
                        DeoptimizeParameters::feedback(&raw const p),
                    ),
                    frame_state,
                    effect,
                    control,
                );
                AdvancedReducer::merge_control_to_end(
                    this as *mut AdvancedReducer,
                    Self::graph(this),
                    Self::common(this),
                    control,
                );
            }
            return AdvancedReducer::replace(Self::dead(this));
        }
        Self::update_states_helper(this, node, conditions, condition, node, condition_is_true, false)
    }

    pub unsafe fn reduce_if(this: *mut Self, node: *mut Node, is_true_branch: bool) -> Reduction {
        // Add the condition to the list arriving from the input branch.
        let branch = NodeProperties::get_control_input(node, 0);
        let from_branch = AdvancedReducerWithControlPathState::<
            BranchCondition,
            { NodeUniqueness::UniqueInstance as u32 },
        >::get_state(
            this as *mut AdvancedReducerWithControlPathState<
                BranchCondition,
                { NodeUniqueness::UniqueInstance as u32 },
            >,
            branch,
        );
        // If we do not know anything about the predecessor, do not propagate just
        // yet because we will have to recompute anyway once we compute the
        // predecessor.
        if !AdvancedReducerWithControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::is_reduced(this as *mut AdvancedReducerWithControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>, branch) {
            return Reducer::no_change();
        }
        let condition = Node::input_at(branch, 0);
        Self::update_states_helper(this, node, from_branch, condition, branch, is_true_branch, true)
    }

    pub unsafe fn reduce_loop(this: *mut Self, node: *mut Node) -> Reduction {
        // Here we rely on having only reducible loops:
        // The loop entry edge always dominates the header, so we can just use
        // the information from the loop entry edge.
        AdvancedReducerWithControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::take_states_from_first_control(this as *mut AdvancedReducerWithControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>, node)
    }

    pub unsafe fn reduce_merge(this: *mut Self, node: *mut Node) -> Reduction {
        // Shortcut for the case when we do not know anything about some
        // input.
        let inputs = Node::inputs(node);
        let mut begin = inputs.begin();
        let end = inputs.end();
        while begin.ne(end) {
            let input = begin.deref();
            if !AdvancedReducerWithControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::is_reduced(this as *mut AdvancedReducerWithControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>, input) {
                return Reducer::no_change();
            }
            InputsConstIterator::inc(&raw mut begin);
        }
        let mut input_it = inputs.begin();
        let mut conditions = AdvancedReducerWithControlPathState::<
            BranchCondition,
            { NodeUniqueness::UniqueInstance as u32 },
        >::get_state(
            this as *mut AdvancedReducerWithControlPathState<
                BranchCondition,
                { NodeUniqueness::UniqueInstance as u32 },
            >,
            input_it.deref(),
        );
        InputsConstIterator::inc(&raw mut input_it);
        // Merge the first input's conditions with the conditions from the other
        // inputs.
        let input_end = inputs.end();
        while input_it.ne(input_end) {
            // Change the current condition block list to a longest common tail of this
            // condition list and the other list. (The common tail should correspond to
            // the list from the common dominator.)
            ControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::reset_to_common_ancestor(&raw mut conditions, AdvancedReducerWithControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::get_state(this as *mut AdvancedReducerWithControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>, input_it.deref()));
            InputsConstIterator::inc(&raw mut input_it);
        }
        AdvancedReducerWithControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::update_states(
            this as *mut AdvancedReducerWithControlPathState<
                BranchCondition,
                { NodeUniqueness::UniqueInstance as u32 },
            >,
            node,
            conditions,
        )
    }

    pub unsafe fn reduce_start(this: *mut Self, node: *mut Node) -> Reduction {
        AdvancedReducerWithControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::update_states(
            this as *mut AdvancedReducerWithControlPathState<
                BranchCondition,
                { NodeUniqueness::UniqueInstance as u32 },
            >,
            node,
            ControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::new(
                AdvancedReducerWithControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::zone(
                    this as *mut AdvancedReducerWithControlPathState<
                        BranchCondition,
                        { NodeUniqueness::UniqueInstance as u32 },
                    >,
                ),
            ),
        )
    }

    pub unsafe fn reduce_other_control(this: *mut Self, node: *mut Node) -> Reduction {
        AdvancedReducerWithControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::take_states_from_first_control(this as *mut AdvancedReducerWithControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>, node)
    }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate(Self::jsgraph(this)) }

    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph)
    }
}
