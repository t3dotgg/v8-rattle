// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/dead-code-elimination.cc, src/compiler/dead-code-elimination.h

use crate::src::codegen::machine_type::{MachineRepresentation, machine_representation};
use crate::src::compiler::common_operator::{CommonOperatorBuilder, DeadValueRepresentationOf, PhiRepresentationOf};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::node::{Node, Node_Inputs_const_iterator, Node_Uses_const_iterator};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::internal_ZoneVector_Node_ptr_45226;

impl DeadCodeElimination {
    pub unsafe fn ctor(
        this: *mut Self,
        editor: *mut AdvancedReducer_Editor,
        graph: *mut TFGraph,
        common: *mut CommonOperatorBuilder,
        temp_zone: *mut Zone,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const DeadCodeElimination_VTABLE.0.0.slots as *const rt::Table;
        (*this).graph_ = graph;
        (*this).common_ = common;
        (*this).dead_ = TFGraph::NewNode(graph, CommonOperatorBuilder::Dead(common));
        (*this).zone_ = temp_zone;
        NodeProperties::SetType((*this).dead_, Type::None_());
    }
}

// True if we can guarantee that {node} will never actually produce a value or
// effect.
pub unsafe fn NoReturn(node: *mut Node) -> bool {
    Node::opcode(node) as i32 == IrOpcode::kDead as i32
        || Node::opcode(node) as i32 == IrOpcode::kUnreachable as i32
        || Node::opcode(node) as i32 == IrOpcode::kDeadValue as i32
        || NodeProperties::GetTypeOrAny(node).IsNone()
}

pub unsafe fn FindDeadInput(node: *mut Node) -> *mut Node {
    let range_1 = Node::inputs(node);
    let mut begin_1: Node_Inputs_const_iterator = range_1.begin();
    let end_1: Node_Inputs_const_iterator = range_1.end();
    while begin_1.op_ne(end_1) {
        let input: *mut Node = begin_1.op_deref();
        if NoReturn(input) {
            return input;
        }
        Node_Inputs_const_iterator::op_inc(&raw mut begin_1);
    }
    std::ptr::null_mut::<Node>()
}

impl DeadCodeElimination {
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcode::kEnd => Self::ReduceEnd(this, node),
            IrOpcode::kLoop | IrOpcode::kMerge => Self::ReduceLoopOrMerge(this, node),
            IrOpcode::kLoopExit => Self::ReduceLoopExit(this, node),
            IrOpcode::kUnreachable | IrOpcode::kIfException => Self::ReduceUnreachableOrIfException(this, node),
            IrOpcode::kPhi => Self::ReducePhi(this, node),
            IrOpcode::kEffectPhi => Self::ReduceEffectPhi(this, node),
            IrOpcode::kDeoptimize | IrOpcode::kReturn | IrOpcode::kTerminate | IrOpcode::kTailCall => {
                Self::ReduceDeoptimizeOrReturnOrTerminateOrTailCall(this, node)
            }
            IrOpcode::kThrow => Self::PropagateDeadControl(this, node),
            IrOpcode::kBranch | IrOpcode::kSwitch => Self::ReduceBranchOrSwitch(this, node),
            _ => Self::ReduceNode(this, node),
        }
    }

    pub unsafe fn PropagateDeadControl(this: *mut Self, node: *mut Node) -> Reduction {
        let control = NodeProperties::GetControlInput(node, 0);
        if Node::opcode(control) as i32 == IrOpcode::kDead as i32 {
            return AdvancedReducer::Replace(control);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceEnd(this: *mut Self, node: *mut Node) -> Reduction {
        let inputs = Node::inputs(node);
        let mut live_input_count: i32 = 0;
        for i in 0..inputs.count() {
            let input: *mut Node = inputs.op_index(i);
            // Skip dead inputs.
            if Node::opcode(input) as i32 == IrOpcode::kDead as i32 {
                continue;
            }
            // Compact live inputs.
            if i != live_input_count {
                Node::ReplaceInput(node, live_input_count, input);
            }
            live_input_count = live_input_count.wrapping_add(1);
        }
        if live_input_count == 0 {
            return AdvancedReducer::Replace(Self::dead(this));
        } else if live_input_count < inputs.count() {
            Node::TrimInputCount(node, live_input_count);
            NodeProperties::ChangeOp(node, CommonOperatorBuilder::End(Self::common(this), live_input_count as usize));
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceLoopOrMerge(this: *mut Self, node: *mut Node) -> Reduction {
        let inputs = Node::inputs(node);
        // Count the number of live inputs to {node} and compact them on the fly, also
        // compacting the inputs of the associated {Phi} and {EffectPhi} uses at the
        // same time.  We consider {Loop}s dead even if only the first control input
        // is dead.
        let mut live_input_count: i32 = 0;
        if Node::opcode(node) as i32 != IrOpcode::kLoop as i32
            || Node::opcode(Node::InputAt(node, 0)) as i32 != IrOpcode::kDead as i32
        {
            for i in 0..inputs.count() {
                let input: *mut Node = inputs.op_index(i);
                // Skip dead inputs.
                if Node::opcode(input) as i32 == IrOpcode::kDead as i32 {
                    continue;
                }
                // Compact live inputs.
                if live_input_count != i {
                    Node::ReplaceInput(node, live_input_count, input);
                    let range_1 = Node::uses(node);
                    let mut begin_1: Node_Uses_const_iterator = range_1.begin();
                    let end_1: Node_Uses_const_iterator = range_1.end();
                    while begin_1.op_ne(end_1) {
                        let use_: *mut Node = begin_1.op_deref();
                        if NodeProperties::IsPhi(use_) {
                            Node::ReplaceInput(use_, live_input_count, Node::InputAt(use_, i));
                        }
                        Node_Uses_const_iterator::op_inc(&raw mut begin_1);
                    }
                }
                live_input_count = live_input_count.wrapping_add(1);
            }
        }
        if live_input_count == 0 {
            return AdvancedReducer::Replace(Self::dead(this));
        } else if live_input_count == 1 {
            let mut loop_exits = internal_ZoneVector_Node_ptr_45226::new((*this).zone_);
            // Due to compaction above, the live input is at offset 0.
            let range_2 = Node::uses(node);
            let mut begin_2: Node_Uses_const_iterator = range_2.begin();
            let end_2: Node_Uses_const_iterator = range_2.end();
            while begin_2.op_ne(end_2) {
                let use_: *mut Node = begin_2.op_deref();
                if NodeProperties::IsPhi(use_) {
                    AdvancedReducer::Replace_Node_ptr_Node_ptr(
                        this as *mut AdvancedReducer,
                        use_,
                        Node::InputAt(use_, 0),
                    );
                } else if Node::opcode(use_) as i32 == IrOpcode::kLoopExit as i32 && Node::InputAt(use_, 1) == node {
                    // Remember the loop exits so that we can mark their loop input dead.
                    // This has to be done after the use list iteration so that we do
                    // not mutate the use list while it is being iterated.
                    internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
                        &raw mut loop_exits,
                        &raw const use_,
                    );
                } else if Node::opcode(use_) as i32 == IrOpcode::kTerminate as i32 {
                    AdvancedReducer::Replace_Node_ptr_Node_ptr(this as *mut AdvancedReducer, use_, Self::dead(this));
                }
                Node_Uses_const_iterator::op_inc(&raw mut begin_2);
            }
            for loop_exit in rt::values(
                internal_ZoneVector_Node_ptr_45226::begin(&raw mut loop_exits),
                internal_ZoneVector_Node_ptr_45226::end(&raw mut loop_exits),
            ) {
                Node::ReplaceInput(loop_exit, 1, Self::dead(this));
                AdvancedReducer::Revisit(this as *mut AdvancedReducer, loop_exit);
            }
            return AdvancedReducer::Replace(Node::InputAt(node, 0));
        }
        // Trim input count for the {Merge} or {Loop} node.
        if live_input_count < inputs.count() {
            // Trim input counts for all phi uses and revisit them.
            let range_4 = Node::uses(node);
            let mut begin_4: Node_Uses_const_iterator = range_4.begin();
            let end_4: Node_Uses_const_iterator = range_4.end();
            while begin_4.op_ne(end_4) {
                let use_: *mut Node = begin_4.op_deref();
                if NodeProperties::IsPhi(use_) {
                    Node::ReplaceInput(use_, live_input_count, node);
                    Self::TrimMergeOrPhi(this, use_, live_input_count);
                    AdvancedReducer::Revisit(this as *mut AdvancedReducer, use_);
                }
                Node_Uses_const_iterator::op_inc(&raw mut begin_4);
            }
            Self::TrimMergeOrPhi(this, node, live_input_count);
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn RemoveLoopExit(this: *mut Self, node: *mut Node) -> Reduction {
        let range_1 = Node::uses(node);
        let mut begin_1: Node_Uses_const_iterator = range_1.begin();
        let end_1: Node_Uses_const_iterator = range_1.end();
        while begin_1.op_ne(end_1) {
            let use_: *mut Node = begin_1.op_deref();
            if Node::opcode(use_) as i32 == IrOpcode::kLoopExitValue as i32
                || Node::opcode(use_) as i32 == IrOpcode::kLoopExitEffect as i32
            {
                AdvancedReducer::Replace_Node_ptr_Node_ptr(this as *mut AdvancedReducer, use_, Node::InputAt(use_, 0));
            }
            Node_Uses_const_iterator::op_inc(&raw mut begin_1);
        }
        let control = NodeProperties::GetControlInput(node, 0);
        AdvancedReducer::Replace_Node_ptr_Node_ptr(this as *mut AdvancedReducer, node, control);
        AdvancedReducer::Replace(control)
    }

    pub unsafe fn ReduceNode(this: *mut Self, node: *mut Node) -> Reduction {
        let effect_input_count = Operator::EffectInputCount(Node::op(node));
        let control_input_count = Operator::ControlInputCount(Node::op(node));
        if control_input_count == 1 {
            let reduction = Self::PropagateDeadControl(this, node);
            if reduction.Changed() {
                return reduction;
            }
        }
        if effect_input_count == 0 && (control_input_count == 0 || Operator::ControlOutputCount(Node::op(node)) == 0) {
            return Self::ReducePureNode(this, node);
        }
        if effect_input_count > 0 {
            return Self::ReduceEffectNode(this, node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReducePhi(this: *mut Self, node: *mut Node) -> Reduction {
        let reduction = Self::PropagateDeadControl(this, node);
        if reduction.Changed() {
            return reduction;
        }
        let rep = PhiRepresentationOf(Node::op(node));
        if rep == machine_representation::kNone || NodeProperties::GetTypeOrAny(node).IsNone() {
            return AdvancedReducer::Replace(Self::DeadValue(this, node, rep));
        }
        let input_count = Operator::ValueInputCount(Node::op(node));
        for i in 0..input_count {
            let input = NodeProperties::GetValueInput(node, i);
            if Node::opcode(input) as i32 == IrOpcode::kDeadValue as i32
                && DeadValueRepresentationOf(Node::op(input)) != rep
            {
                NodeProperties::ReplaceValueInput(node, Self::DeadValue(this, input, rep), i);
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceEffectPhi(this: *mut Self, node: *mut Node) -> Reduction {
        let mut reduction = Self::PropagateDeadControl(this, node);
        if reduction.Changed() {
            return reduction;
        }
        let merge = NodeProperties::GetControlInput(node, 0);
        let input_count = Operator::EffectInputCount(Node::op(node));
        for i in 0..input_count {
            let effect = NodeProperties::GetEffectInput(node, i);
            if Node::opcode(effect) as i32 == IrOpcode::kUnreachable as i32 {
                // If Unreachable hits an effect phi, we can re-connect the effect chain
                // to the graph end and delete the corresponding inputs from the merge and
                // phi nodes.
                let control = NodeProperties::GetControlInput(merge, i);
                let throw_node = TFGraph::NewNode_Node_ptr_Node_ptr(
                    (*this).graph_,
                    CommonOperatorBuilder::Throw((*this).common_),
                    effect,
                    control,
                );
                AdvancedReducer::MergeControlToEnd(
                    this as *mut AdvancedReducer,
                    (*this).graph_,
                    (*this).common_,
                    throw_node,
                );
                NodeProperties::ReplaceEffectInput(node, (*this).dead_, i);
                NodeProperties::ReplaceControlInput(merge, (*this).dead_, i);
                AdvancedReducer::Revisit(this as *mut AdvancedReducer, merge);
                reduction = Reducer::Changed(node);
            }
        }
        reduction
    }

    pub unsafe fn ReducePureNode(this: *mut Self, node: *mut Node) -> Reduction {
        if Node::opcode(node) as i32 == IrOpcode::kDeadValue as i32 {
            return Reducer::NoChange();
        }
        let input = FindDeadInput(node);
        if !input.is_null() {
            return AdvancedReducer::Replace(Self::DeadValue(this, input, machine_representation::kNone));
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceUnreachableOrIfException(this: *mut Self, node: *mut Node) -> Reduction {
        let reduction = Self::PropagateDeadControl(this, node);
        if reduction.Changed() {
            return reduction;
        }
        let effect = NodeProperties::GetEffectInput(node, 0);
        if Node::opcode(effect) as i32 == IrOpcode::kDead as i32 {
            return AdvancedReducer::Replace(effect);
        }
        if Node::opcode(effect) as i32 == IrOpcode::kUnreachable as i32 {
            return AdvancedReducer::Replace(effect);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceEffectNode(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::GetEffectInput(node, 0);
        if Node::opcode(effect) as i32 == IrOpcode::kDead as i32 {
            return AdvancedReducer::Replace(effect);
        }
        let input = FindDeadInput(node);
        if !input.is_null() {
            if Node::opcode(effect) as i32 == IrOpcode::kUnreachable as i32 {
                AdvancedReducer::RelaxEffectsAndControls(this as *mut AdvancedReducer, node);
                return AdvancedReducer::Replace(Self::DeadValue(this, input, machine_representation::kNone));
            }
            let control: *mut Node = if Operator::ControlInputCount(Node::op(node)) == 1 {
                NodeProperties::GetControlInput(node, 0)
            } else {
                TFGraph::start(Self::graph(this))
            };
            let unreachable = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Unreachable(Self::common(this)),
                effect,
                control,
            );
            NodeProperties::SetType(unreachable, Type::None_());
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                Self::DeadValue(this, input, machine_representation::kNone),
                node,
                control,
            );
            return AdvancedReducer::Replace(unreachable);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceDeoptimizeOrReturnOrTerminateOrTailCall(this: *mut Self, node: *mut Node) -> Reduction {
        let reduction = Self::PropagateDeadControl(this, node);
        if reduction.Changed() {
            return reduction;
        }
        // Terminate nodes are not part of actual control flow, so they should never
        // be replaced with Throw.
        if Node::opcode(node) as i32 != IrOpcode::kTerminate as i32 && !FindDeadInput(node).is_null() {
            let mut effect = NodeProperties::GetEffectInput(node, 0);
            let control = NodeProperties::GetControlInput(node, 0);
            if Node::opcode(effect) as i32 != IrOpcode::kUnreachable as i32 {
                effect = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Unreachable(Self::common(this)),
                    effect,
                    control,
                );
                NodeProperties::SetType(effect, Type::None_());
            }
            Node::TrimInputCount(node, 2);
            Node::ReplaceInput(node, 0, effect);
            Node::ReplaceInput(node, 1, control);
            NodeProperties::ChangeOp(node, CommonOperatorBuilder::Throw(Self::common(this)));
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceLoopExit(this: *mut Self, node: *mut Node) -> Reduction {
        let control = NodeProperties::GetControlInput(node, 0);
        let loop_ = NodeProperties::GetControlInput(node, 1);
        if Node::opcode(control) as i32 == IrOpcode::kDead as i32
            || Node::opcode(loop_) as i32 == IrOpcode::kDead as i32
        {
            return Self::RemoveLoopExit(this, node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceBranchOrSwitch(this: *mut Self, node: *mut Node) -> Reduction {
        let reduction = Self::PropagateDeadControl(this, node);
        if reduction.Changed() {
            return reduction;
        }
        let condition = NodeProperties::GetValueInput(node, 0);
        if Node::opcode(condition) as i32 == IrOpcode::kDeadValue as i32 {
            // Branches or switches on {DeadValue} must originate from unreachable code
            // and cannot matter. Due to schedule freedom between the effect and the
            // control chain, they might still appear in reachable code. Remove them by
            // always choosing the first projection.
            let projection_cnt = Operator::ControlOutputCount(Node::op(node)) as usize;
            let projections =
                Zone::internal_AllocateArray_Node_ptr_Node_ptr_array_usize_115_42a0f((*this).zone_, projection_cnt);
            NodeProperties::CollectControlProjections(node, projections, projection_cnt);
            AdvancedReducer::Replace_Node_ptr_Node_ptr(
                this as *mut AdvancedReducer,
                *projections.add(0),
                NodeProperties::GetControlInput(node, 0),
            );
            return AdvancedReducer::Replace(Self::dead(this));
        }
        Reducer::NoChange()
    }

    pub unsafe fn TrimMergeOrPhi(this: *mut Self, node: *mut Node, size: i32) {
        let op = CommonOperatorBuilder::ResizeMergeOrPhi(Self::common(this), Node::op(node), size);
        Node::TrimInputCount(node, OperatorProperties::GetTotalInputCount(op));
        NodeProperties::ChangeOp(node, op);
    }

    pub unsafe fn DeadValue(this: *mut Self, mut node: *mut Node, rep: MachineRepresentation) -> *mut Node {
        if Node::opcode(node) as i32 == IrOpcode::kDeadValue as i32 {
            if rep == DeadValueRepresentationOf(Node::op(node)) {
                return node;
            }
            node = NodeProperties::GetValueInput(node, 0);
        }
        let dead_value = TFGraph::NewNode_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::DeadValue(Self::common(this), rep, 1),
            node,
        );
        NodeProperties::SetType(dead_value, Type::None_());
        dead_value
    }
}

// Propagates {Dead} control and {DeadValue} values through the graph and
// thereby removes dead code.
// We detect dead values based on types, replacing uses of nodes with
// {Type::None()} with {DeadValue}. A pure node (other than a phi) using
// {DeadValue} is replaced by {DeadValue}. When {DeadValue} hits the effect
// chain, a crashing {Unreachable} node is inserted and the rest of the effect
// chain is collapsed. We wait for Turboshaft to prune graphs after
// {Unreachable}, since this is much easier if there is no floating control.
// {DeadValue} has an input, which has to have {Type::None()}. This input is
// important to maintain the dependency on the cause of the unreachable code.
// {Unreachable} has a value output and {Type::None()} so it can be used by
// {DeadValue}.
// {DeadValue} nodes track a {MachineRepresentation} so they can be lowered to a
// value-producing node. {DeadValue} has the runtime semantics of crashing and
// behaves like a constant of its representation so it can be used in gap moves.
// Since phi nodes are the only remaining use of {DeadValue}, this
// representation is only adjusted for uses by phi nodes.
// In contrast to {DeadValue}, {Dead} can never remain in the graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeElimination {
    pub base: AdvancedReducer,
    pub graph_: *mut TFGraph,
    pub common_: *mut CommonOperatorBuilder,
    pub dead_: *mut Node,
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeElimination_vtable {
    pub destroy: unsafe fn(*mut DeadCodeElimination),
    pub delete: unsafe fn(*mut DeadCodeElimination),
    pub reducer_name: unsafe fn(*const DeadCodeElimination) -> *const i8,
    pub Finalize: unsafe fn(*mut DeadCodeElimination),
    pub Reduce: unsafe fn(*mut DeadCodeElimination, *mut Node) -> Reduction,
}

pub static DeadCodeElimination_VTABLE: rt::Const<(rt::VTable<DeadCodeElimination_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeadCodeElimination_vtable {
            destroy: DeadCodeElimination::dtor,
            delete: |p0| unsafe {
                DeadCodeElimination::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: DeadCodeElimination::reducer_name,
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: DeadCodeElimination::Reduce,
        },
    },));

impl DeadCodeElimination {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"DeadCodeElimination".as_ptr() }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { (*this).graph_ }

    #[inline]
    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder { (*this).common_ }

    #[inline]
    pub unsafe fn dead(this: *const Self) -> *mut Node { (*this).dead_ }
}
