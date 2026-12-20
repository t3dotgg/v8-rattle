// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/branch-elimination.cc, src/compiler/branch-elimination.h

use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_be768};
use crate::src::codegen::machine_type::machine_representation;
use crate::src::compiler::common_operator::{
    BranchParametersOf, BranchSemantics, CommonOperatorBuilder, DeoptimizeParameters, DeoptimizeParametersOf,
    branch_semantics,
};
use crate::src::compiler::control_path_state::{AdvancedReducerWithControlPathState, ControlPathState};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Edge, Node, Node_Inputs_const_iterator, Node_UseEdges_iterator, Node_Uses_const_iterator};
use crate::src::compiler::node_matchers::IntMatcher;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::execution::isolate::Isolate;
use crate::src::zone::zone::Zone;

impl BranchElimination {
    pub unsafe fn ctor(
        this: *mut Self,
        editor: *mut AdvancedReducer_Editor,
        js_graph: *mut JSGraph,
        zone: *mut Zone,
        phase: BranchElimination_Phase,
    ) {
        *(this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>) = AdvancedReducerWithControlPathState::<BranchCondition, 0>::compiler_new_Editor_ptr_Zone_ptr_TFGraph_ptr_00636(editor, zone, MachineGraph::graph(js_graph as *const MachineGraph));
        *(this as *mut *const rt::Table) = &raw const BranchElimination_VTABLE.0.0.slots as *const rt::Table;
        (*this).jsgraph_ = js_graph;
        (*this).dead_ = MachineGraph::Dead(js_graph as *mut MachineGraph);
        (*this).phase_ = phase;
    }

    pub unsafe fn dtor(this: *mut Self) {
        AdvancedReducerWithControlPathState::<BranchCondition, 0>::compiler_dtor_69731(
            this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>,
        );
    }

    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcode::kDead => Reducer::NoChange(),
            IrOpcode::kDeoptimizeIf | IrOpcode::kDeoptimizeUnless => Self::ReduceDeoptimizeConditional(this, node),
            IrOpcode::kMerge => Self::ReduceMerge(this, node),
            IrOpcode::kLoop => Self::ReduceLoop(this, node),
            IrOpcode::kBranch => Self::ReduceBranch(this, node),
            IrOpcode::kIfFalse => Self::ReduceIf(this, node, false),
            IrOpcode::kIfTrue => Self::ReduceIf(this, node, true),
            IrOpcode::kTrapIf | IrOpcode::kTrapUnless => Self::ReduceTrapConditional(this, node),
            IrOpcode::kStart => Self::ReduceStart(this, node),
            _ => {
                if Operator::ControlOutputCount(Node::op(node)) > 0 {
                    Self::ReduceOtherControl(this, node)
                } else {
                    Reducer::NoChange()
                }
            }
        }
    }

    pub unsafe fn SimplifyBranchCondition(this: *mut Self, branch: *mut Node) {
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

        let SemanticsOf = BranchElimination_SimplifyBranchCondition_Lambda { phase: (*this).phase_ };
        let mut merge = NodeProperties::GetControlInput(branch, 0);
        if Node::opcode(merge) != IrOpcode::kMerge {
            return;
        }
        let condition = Node::InputAt(branch, 0);
        let semantics = BranchElimination_SimplifyBranchCondition_Lambda::call(&raw const SemanticsOf, branch);
        let graph = MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph);
        rt::local!(phi_inputs, base_SmallVector_fb147<*mut Node, 2>);
        <base_SmallVector_fb147<*mut Node, 2>>::ctor::<{ base_kInlineSize_be768 }>(phi_inputs);
        let _phi_inputs = rt::guard(phi_inputs);
        let inputs = Node::inputs(merge);
        let input_count = inputs.count();
        let mut i: i32 = 0;
        while i != input_count {
            let input = inputs.op_index(i);
            let from_input =
                AdvancedReducerWithControlPathState::<BranchCondition, 0>::compiler_GetState_Node_ptr_21eaa(
                    this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>,
                    input,
                );
            let mut branch_condition =
                ControlPathState::<BranchCondition, 0>::compiler_LookupState_Node_ptr_const_caadc(
                    &raw const from_input,
                    condition,
                );
            if !BranchCondition::IsSet(&raw mut branch_condition) {
                return;
            }
            if BranchElimination_SimplifyBranchCondition_Lambda::call(&raw const SemanticsOf, branch_condition.branch)
                != semantics
            {
                return;
            }
            let condition_value = branch_condition.is_true;
            if semantics == branch_semantics::kJS {
                <base_SmallVector_fb147<*mut Node, 2>>::emplace_back_TNode_Boolean(
                    phi_inputs,
                    &mut JSGraph::BooleanConstant(Self::jsgraph(this), condition_value),
                );
            } else {
                <base_SmallVector_fb147<*mut Node, 2>>::base_emplace_back_T_219_b70d1(
                    phi_inputs,
                    &mut if condition_value {
                        TFGraph::NewNode(
                            graph,
                            CommonOperatorBuilder::Int32Constant(
                                MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                                1,
                            ),
                        )
                    } else {
                        TFGraph::NewNode(
                            graph,
                            CommonOperatorBuilder::Int32Constant(
                                MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                                0,
                            ),
                        )
                    },
                );
            }
            i = i.wrapping_add(1);
        }
        <base_SmallVector_fb147<*mut Node, 2>>::base_emplace_back_T_219_b70d1(phi_inputs, &raw mut merge);
        let new_phi = TFGraph::NewNode_i32(
            graph,
            CommonOperatorBuilder::Phi(
                Self::common(this),
                if semantics == branch_semantics::kJS {
                    machine_representation::kTagged
                } else {
                    machine_representation::kWord32
                },
                input_count,
            ),
            input_count.wrapping_add(1),
            <base_SmallVector_fb147<*mut Node, 2>>::at(phi_inputs, 0),
            false,
        );
        // Replace the branch condition with the new phi.
        NodeProperties::ReplaceValueInput(branch, new_phi, 0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchElimination_SimplifyBranchCondition_Lambda {
    pub phase: BranchElimination_Phase,
}

impl BranchElimination_SimplifyBranchCondition_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, branch: *mut Node) -> BranchSemantics {
        let mut semantics = branch_semantics::kUnspecified;
        if Node::opcode(branch) == IrOpcode::kBranch {
            semantics = (*BranchParametersOf(Node::op(branch))).semantics();
        }
        if semantics == branch_semantics::kUnspecified {
            semantics = if (*this).phase == BranchElimination::kEARLY {
                branch_semantics::kJS
            } else {
                branch_semantics::kMachine
            };
        }
        semantics
    }
}

impl BranchElimination {
    pub unsafe fn TryEliminateBranchWithPhiCondition(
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

        if !Node::OwnedBy(phi, branch) {
            return false;
        }
        if Node::InputCount(phi) != 3 {
            return false;
        }
        if Node::InputAt(phi, 2) != merge {
            return false;
        }
        if Node::UseCount(merge) != 2 {
            return false;
        }
        let phi_inputs = Node::inputs(phi);
        let first_value = phi_inputs.op_index(0);
        let second_value = phi_inputs.op_index(1);
        if Node::opcode(first_value) != IrOpcode::kInt32Constant
            || Node::opcode(second_value) != IrOpcode::kInt32Constant
        {
            return false;
        }
        let merge_inputs = Node::inputs(merge);
        let predecessor0 = merge_inputs.op_index(0);
        let predecessor1 = merge_inputs.op_index(1);
        let projections = Zone::internal_AllocateArray_usize_115_76b27::<*mut Node>(
            AdvancedReducerWithControlPathState::<BranchCondition, 0>::zone(
                this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>,
            ),
            2,
        );
        NodeProperties::CollectControlProjections(branch, projections, 2);
        let branch_true = *projections.add(0);
        let branch_false = *projections.add(1);
        // The input values of phi should be true(1) and false(0).
        let mfirst_value = IntMatcher::<i32, 27>::compiler_new_Node_ptr_ebc54(first_value);
        let msecond_value = IntMatcher::<i32, 27>::compiler_new_Node_ptr_ebc54(second_value);
        let predecessor_true: *mut Node;
        let predecessor_false: *mut Node;
        if IntMatcher::<i32, 27>::Is(&raw const mfirst_value, &1)
            && IntMatcher::<i32, 27>::Is(&raw const msecond_value, &0)
        {
            predecessor_true = predecessor0;
            predecessor_false = predecessor1;
        } else if IntMatcher::<i32, 27>::Is(&raw const mfirst_value, &0)
            && IntMatcher::<i32, 27>::Is(&raw const msecond_value, &1)
        {
            predecessor_true = predecessor1;
            predecessor_false = predecessor0;
        } else {
            return false;
        }
        // Merge the branches successors into its predecessors.
        let range_1 = Node::use_edges(branch_true);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let mut edge = begin_1.op_deref();
            Edge::UpdateTo(&raw mut edge, predecessor_true);
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
        let range_2 = Node::use_edges(branch_false);
        let mut begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.op_ne(end_2) {
            let mut edge = begin_2.op_deref();
            Edge::UpdateTo(&raw mut edge, predecessor_false);
            Node_UseEdges_iterator::op_inc(&raw mut begin_2);
        }
        Node::Kill(branch_true);
        Node::Kill(branch_false);
        Node::Kill(branch);
        Node::Kill(phi);
        Node::Kill(merge);
        true
    }

    pub unsafe fn ReduceBranch(this: *mut Self, node: *mut Node) -> Reduction {
        let condition = Node::InputAt(node, 0);
        let control_input = NodeProperties::GetControlInput(node, 0);
        if !AdvancedReducerWithControlPathState::<BranchCondition, 0>::IsReduced(
            this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>,
            control_input,
        ) {
            return Reducer::NoChange();
        }
        let from_input = AdvancedReducerWithControlPathState::<BranchCondition, 0>::compiler_GetState_Node_ptr_21eaa(
            this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>,
            control_input,
        );
        // If we know the condition we can discard the branch.
        let mut branch_condition = ControlPathState::<BranchCondition, 0>::compiler_LookupState_Node_ptr_const_caadc(
            &raw const from_input,
            condition,
        );
        if BranchCondition::IsSet(&raw mut branch_condition) {
            let condition_value = branch_condition.is_true;
            let range_1 = Node::uses(node);
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.end();
            while begin_1.op_ne(end_1) {
                let use_ = begin_1.op_deref();
                match Node::opcode(use_) {
                    IrOpcode::kIfTrue => {
                        AdvancedReducer::Replace_Node_ptr_Node_ptr(
                            this as *mut AdvancedReducer,
                            use_,
                            if condition_value { control_input } else { Self::dead(this) },
                        );
                    }
                    IrOpcode::kIfFalse => {
                        AdvancedReducer::Replace_Node_ptr_Node_ptr(
                            this as *mut AdvancedReducer,
                            use_,
                            if condition_value { Self::dead(this) } else { control_input },
                        );
                    }
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
                Node_Uses_const_iterator::op_inc(&raw mut begin_1);
            }
            return AdvancedReducer::Replace(Self::dead(this));
        }
        Self::SimplifyBranchCondition(this, node);
        // Try to reduce the pattern that branch condition comes from phi node.
        if Node::opcode(condition) == IrOpcode::kPhi && Node::opcode(control_input) == IrOpcode::kMerge {
            if Self::TryEliminateBranchWithPhiCondition(this, node, condition, control_input) {
                return AdvancedReducer::Replace(Self::dead(this));
            }
        }
        // Trigger revisits of the IfTrue/IfFalse projections, since they depend on
        // the branch condition.
        let range_2 = Node::uses(node);
        let mut begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.op_ne(end_2) {
            let use_ = begin_2.op_deref();
            AdvancedReducer::Revisit(this as *mut AdvancedReducer, use_);
            Node_Uses_const_iterator::op_inc(&raw mut begin_2);
        }
        AdvancedReducerWithControlPathState::<BranchCondition, 0>::compiler_TakeStatesFromFirstControl_Node_ptr_7c317(
            this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>,
            node,
        )
    }

    pub unsafe fn ReduceTrapConditional(this: *mut Self, node: *mut Node) -> Reduction {
        let trapping_condition = Node::opcode(node) == IrOpcode::kTrapIf;
        let condition = Node::InputAt(node, 0);
        let control_input = NodeProperties::GetControlInput(node, 0);
        // If we do not know anything about the predecessor, do not propagate just
        // yet because we will have to recompute anyway once we compute the
        // predecessor.
        if !AdvancedReducerWithControlPathState::<BranchCondition, 0>::IsReduced(
            this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>,
            control_input,
        ) {
            return Reducer::NoChange();
        }
        let from_input = AdvancedReducerWithControlPathState::<BranchCondition, 0>::compiler_GetState_Node_ptr_21eaa(
            this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>,
            control_input,
        );
        let mut branch_condition = ControlPathState::<BranchCondition, 0>::compiler_LookupState_Node_ptr_const_caadc(
            &raw const from_input,
            condition,
        );
        if BranchCondition::IsSet(&raw mut branch_condition) {
            let condition_value = branch_condition.is_true;
            if condition_value == trapping_condition {
                // This will always trap. Mark its outputs as dead and connect it to
                // graph()->end().
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    Self::dead(this),
                    Self::dead(this),
                    Self::dead(this),
                );
                let control = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Throw(Self::common(this)),
                    node,
                    node,
                );
                AdvancedReducer::MergeControlToEnd(
                    this as *mut AdvancedReducer,
                    Self::graph(this),
                    Self::common(this),
                    control,
                );
                return Reducer::Changed(node);
            } else {
                // This will not trap, remove it by relaxing effect/control.
                AdvancedReducer::RelaxEffectsAndControls(this as *mut AdvancedReducer, node);
                let control = NodeProperties::GetControlInput(node, 0);
                Node::Kill(node);
                // Irrelevant argument
                return AdvancedReducer::Replace(control);
            }
        }
        Self::UpdateStatesHelper(this, node, from_input, condition, node, !trapping_condition, false)
    }

    pub unsafe fn ReduceDeoptimizeConditional(this: *mut Self, node: *mut Node) -> Reduction {
        let condition_is_true = Node::opcode(node) == IrOpcode::kDeoptimizeUnless;
        let p = *DeoptimizeParametersOf(Node::op(node));
        let condition = NodeProperties::GetValueInput(node, 0);
        let frame_state = NodeProperties::GetValueInput(node, 1);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let mut control = NodeProperties::GetControlInput(node, 0);
        // If we do not know anything about the predecessor, do not propagate just
        // yet because we will have to recompute anyway once we compute the
        // predecessor.
        if !AdvancedReducerWithControlPathState::<BranchCondition, 0>::IsReduced(
            this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>,
            control,
        ) {
            return Reducer::NoChange();
        }
        let conditions = AdvancedReducerWithControlPathState::<BranchCondition, 0>::compiler_GetState_Node_ptr_21eaa(
            this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>,
            control,
        );
        let mut branch_condition = ControlPathState::<BranchCondition, 0>::compiler_LookupState_Node_ptr_const_caadc(
            &raw const conditions,
            condition,
        );
        if BranchCondition::IsSet(&raw mut branch_condition) {
            // If we know the condition we can discard the branch.
            let condition_value = branch_condition.is_true;
            if condition_is_true == condition_value {
                // We don't update the conditions here, because we're replacing {node}
                // with the {control} node that already contains the right information.
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    Self::dead(this),
                    effect,
                    control,
                );
            } else {
                control = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Deoptimize(
                        Self::common(this),
                        DeoptimizeParameters::reason(&raw const p),
                        DeoptimizeParameters::feedback(&raw const p),
                    ),
                    frame_state,
                    effect,
                    control,
                );
                AdvancedReducer::MergeControlToEnd(
                    this as *mut AdvancedReducer,
                    Self::graph(this),
                    Self::common(this),
                    control,
                );
            }
            return AdvancedReducer::Replace(Self::dead(this));
        }
        Self::UpdateStatesHelper(this, node, conditions, condition, node, condition_is_true, false)
    }

    pub unsafe fn ReduceIf(this: *mut Self, node: *mut Node, is_true_branch: bool) -> Reduction {
        // Add the condition to the list arriving from the input branch.
        let branch = NodeProperties::GetControlInput(node, 0);
        let from_branch = AdvancedReducerWithControlPathState::<BranchCondition, 0>::compiler_GetState_Node_ptr_21eaa(
            this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>,
            branch,
        );
        // If we do not know anything about the predecessor, do not propagate just
        // yet because we will have to recompute anyway once we compute the
        // predecessor.
        if !AdvancedReducerWithControlPathState::<BranchCondition, 0>::IsReduced(
            this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>,
            branch,
        ) {
            return Reducer::NoChange();
        }
        let condition = Node::InputAt(branch, 0);
        Self::UpdateStatesHelper(this, node, from_branch, condition, branch, is_true_branch, true)
    }

    pub unsafe fn ReduceLoop(this: *mut Self, node: *mut Node) -> Reduction {
        // Here we rely on having only reducible loops:
        // The loop entry edge always dominates the header, so we can just use
        // the information from the loop entry edge.
        AdvancedReducerWithControlPathState::<BranchCondition, 0>::compiler_TakeStatesFromFirstControl_Node_ptr_7c317(
            this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>,
            node,
        )
    }

    pub unsafe fn ReduceMerge(this: *mut Self, node: *mut Node) -> Reduction {
        // Shortcut for the case when we do not know anything about some
        // input.
        let inputs = Node::inputs(node);
        let mut begin_1 = inputs.begin();
        let end_1 = inputs.end();
        while begin_1.op_ne(end_1) {
            let input = begin_1.op_deref();
            if !AdvancedReducerWithControlPathState::<BranchCondition, 0>::IsReduced(
                this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>,
                input,
            ) {
                return Reducer::NoChange();
            }
            Node_Inputs_const_iterator::op_inc(&raw mut begin_1);
        }
        let mut input_it = inputs.begin();
        let mut conditions =
            AdvancedReducerWithControlPathState::<BranchCondition, 0>::compiler_GetState_Node_ptr_21eaa(
                this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>,
                input_it.op_deref(),
            );
        Node_Inputs_const_iterator::op_inc(&raw mut input_it);
        // Merge the first input's conditions with the conditions from the other
        // inputs.
        let input_end = inputs.end();
        while input_it.op_ne(input_end) {
            // Change the current condition block list to a longest common tail of this
            // condition list and the other list. (The common tail should correspond to
            // the list from the common dominator.)
            ControlPathState::<BranchCondition, 0>::ResetToCommonAncestor_ControlPathState_BranchCondition_0(
                &raw mut conditions,
                AdvancedReducerWithControlPathState::<BranchCondition, 0>::compiler_GetState_Node_ptr_21eaa(
                    this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>,
                    input_it.op_deref(),
                ),
            );
            Node_Inputs_const_iterator::op_inc(&raw mut input_it);
        }
        AdvancedReducerWithControlPathState::<BranchCondition, 0>::UpdateStates_Node_ptr_ControlPathState_BranchCondition_0(this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>, node, conditions)
    }

    pub unsafe fn ReduceStart(this: *mut Self, node: *mut Node) -> Reduction {
        AdvancedReducerWithControlPathState::<BranchCondition, 0>::UpdateStates_Node_ptr_ControlPathState_BranchCondition_0(this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>, node, ControlPathState::<BranchCondition, 0>::compiler_new_Zone_ptr_beca1(AdvancedReducerWithControlPathState::<BranchCondition, 0>::zone(this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>)))
    }

    pub unsafe fn ReduceOtherControl(this: *mut Self, node: *mut Node) -> Reduction {
        AdvancedReducerWithControlPathState::<BranchCondition, 0>::compiler_TakeStatesFromFirstControl_Node_ptr_7c317(
            this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>,
            node,
        )
    }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate(Self::jsgraph(this)) }

    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph)
    }
}

/// Represents a condition along with its value in the current control path.
/// Also stores the node that branched on this condition.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCondition {
    pub node: *mut Node,
    pub branch: *mut Node,
    pub is_true: bool,
}

impl BranchCondition {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).node = (*p1).node;
        (*this).branch = (*p1).branch;
        (*this).is_true = (*p1).is_true;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { node: std::ptr::null_mut::<Node>(), branch: std::ptr::null_mut::<Node>(), is_true: false }
    }

    #[inline]
    pub unsafe fn new_Node_ptr(condition: *mut Node, branch: *mut Node, is_true: bool) -> Self {
        Self { node: condition, branch, is_true }
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).node == (*other).node && (*this).branch == (*other).branch && (*this).is_true == (*other).is_true
    }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }

    #[inline]
    pub unsafe fn IsSet(this: *mut Self) -> bool { !(*this).node.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchElimination {
    pub base: AdvancedReducerWithControlPathState<BranchCondition, 0>,
    pub jsgraph_: *mut JSGraph,
    pub dead_: *mut Node,
    pub phase_: BranchElimination_Phase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchElimination_vtable {
    pub destroy: unsafe fn(*mut BranchElimination),
    pub delete: unsafe fn(*mut BranchElimination),
    pub reducer_name: unsafe fn(*const BranchElimination) -> *const i8,
    pub Finalize: unsafe fn(*mut BranchElimination),
    pub Reduce: unsafe fn(*mut BranchElimination, *mut Node) -> Reduction,
}

impl rt::Destroy for BranchElimination {
    #[inline(always)]
    unsafe fn destroy(this: *mut BranchElimination) { BranchElimination::dtor(this) }
}

pub static BranchElimination_VTABLE: rt::Const<(rt::VTable<BranchElimination_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BranchElimination_vtable {
            destroy: BranchElimination::dtor,
            delete: |p0| unsafe {
                BranchElimination::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: BranchElimination::reducer_name,
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: BranchElimination::Reduce,
        },
    },));

/// TODO(nicohartmann@): Remove {Phase} once all Branch operators have
/// specified semantics.
pub type BranchElimination_Phase = u32;
impl BranchElimination {
    pub const kEARLY: BranchElimination_Phase = 0;
    pub const kLATE: BranchElimination_Phase = 1;

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"BranchElimination".as_ptr() }

    #[inline]
    pub unsafe fn UpdateStatesHelper(
        this: *mut Self,
        node: *mut Node,
        prev_conditions: ControlPathState<BranchCondition, 0>,
        current_condition: *mut Node,
        current_branch: *mut Node,
        is_true_branch: bool,
        in_new_block: bool,
    ) -> Reduction {
        AdvancedReducerWithControlPathState::<BranchCondition, 0>::UpdateStates_Node_ptr_ControlPathState_BranchCondition_0_Nod(this as *mut AdvancedReducerWithControlPathState<BranchCondition, 0>, node, prev_conditions, current_condition, BranchCondition::new_Node_ptr(current_condition, current_branch, is_true_branch), in_new_block)
    }

    #[inline]
    pub unsafe fn dead(this: *const Self) -> *mut Node { (*this).dead_ }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }
}
