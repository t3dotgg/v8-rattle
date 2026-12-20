// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/loop-variable-optimizer.cc, src/compiler/loop-variable-optimizer.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__ostream::basic_ostream::{
    endl_i8_char_traits_i8, op_shl_StdoutStream_Node_0, op_shl_i8_array_ref, op_shl_u32_ref,
};
use crate::lib::__tree::{__tree_iterator_d127, __tree_node_3004};
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_i32_3f10};
use crate::lib::queue::queue_Node_ptr_ZoneDeque_Node_ptr;
use crate::src::codegen::machine_type::machine_representation;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::functional_list::{FunctionalList, FunctionalList_iterator};
use crate::src::compiler::node::{Node, Node_UseEdges_iterator, Node_Uses_const_iterator};
use crate::src::compiler::node_aux_data::NodeAuxData;
use crate::src::compiler::node_marker::NodeMarker;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneQueue, ZoneVector, internal_ZoneMap_b5bd3};

impl LoopVariableOptimizer {
    pub unsafe fn ctor(this: *mut Self, graph: *mut TFGraph, common: *mut CommonOperatorBuilder, zone: *mut Zone) {
        (*this).kAssumedLoopEntryIndex = 0;
        (*this).kFirstBackedge = 1;
        (*this).graph_ = graph;
        (*this).common_ = common;
        (*this).zone_ = zone;
        (*this).limits_ =
            NodeAuxData::<FunctionalList<LoopVariableOptimizer_Constraint>>::compiler_new_usize_Zone_ptr_76235(
                TFGraph::NodeCount(graph),
                zone,
            );
        (*this).reduced_ = NodeAuxData::<bool>::compiler_new_usize_Zone_ptr_b5fa9(TFGraph::NodeCount(graph), zone);
        <internal_ZoneMap_b5bd3<i32, *mut InductionVariable>>::ctor(&raw mut (*this).induction_vars_, zone);
    }

    pub unsafe fn Run(this: *mut Self) {
        let mut queue = ZoneQueue::<*mut Node>::new(Self::zone(this));
        let _queue = rt::guard(&raw mut queue);
        queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_T_69f69::<64>(
            &raw mut queue.base,
            &mut TFGraph::start(Self::graph(this)),
        );
        rt::local!(queued, NodeMarker<bool>);
        NodeMarker::<bool>::ctor(queued, Self::graph(this), 2);
        while !queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_empty_const_58325(&raw const queue.base) {
            let node = *queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_front_c336d::<64>(&raw mut queue.base);
            queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_pop_d05ad::<64>(&raw mut queue.base);
            NodeMarker::<bool>::Set(queued, node, false);
            let mut all_inputs_visited = true;
            let inputs_end: i32 = if Node::opcode(node) == IrOpcode::kLoop {
                (*this).kFirstBackedge
            } else {
                Operator::ControlInputCount(Node::op(node))
            };
            for i in 0..inputs_end {
                if !NodeAuxData::<bool>::compiler_Get_Node_ptr_const_9407c(
                    &raw const (*this).reduced_,
                    NodeProperties::GetControlInput(node, i),
                ) {
                    all_inputs_visited = false;
                    break;
                }
            }
            if !all_inputs_visited {
                continue;
            }
            Self::VisitNode(this, node);
            NodeAuxData::<bool>::Set_Node_ptr_bool_ref(&raw mut (*this).reduced_, node, &true);
            // Queue control outputs.
            let range_1 = Node::use_edges(node);
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.end();
            while begin_1.op_ne(end_1) {
                let edge = begin_1.op_deref();
                if NodeProperties::IsControlEdge(edge) && Operator::ControlOutputCount(Node::op(edge.from())) > 0 {
                    let use_ = edge.from();
                    if Node::opcode(use_) == IrOpcode::kLoop && edge.index() != (*this).kAssumedLoopEntryIndex {
                        Self::VisitBackedge(this, node, use_);
                    } else if !NodeMarker::<bool>::compiler_Get_Node_ptr_4777c(queued, use_) {
                        queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_T_64019(&raw mut queue.base, &raw const use_);
                        NodeMarker::<bool>::Set(queued, use_, true);
                    }
                }
                Node_UseEdges_iterator::op_inc(&raw mut begin_1);
            }
        }
    }
}

impl InductionVariable {
    pub unsafe fn AddUpperBound(this: *mut Self, bound: *mut Node, kind: InductionVariable_ConstraintKind) {
        if FlagValues::trace_turbo_loop.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_Node_0(
                        op_shl_i8_array_ref::<StdoutStream, 4>(
                            op_shl_u32_ref::<StdoutStream>(
                                op_shl_i8_array_ref::<StdoutStream, 8>(
                                    op_shl_u32_ref::<StdoutStream>(
                                        op_shl_i8_array_ref::<StdoutStream, 21>(
                                            t_1.live(),
                                            c"New upper bound for ".as_ptr() as *const [i8; 21],
                                        ),
                                        Node::id(Self::phi(this)),
                                    ),
                                    c" (loop ".as_ptr() as *const [i8; 8],
                                ),
                                Node::id(NodeProperties::GetControlInput(Self::phi(this), 0)),
                            ),
                            c"): ".as_ptr() as *const [i8; 4],
                        ),
                        bound,
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        ZoneVector::<InductionVariable_Bound>::internal_push_back_T_ed28d(
            &raw mut (*this).upper_bounds_,
            &mut InductionVariable_Bound::new(bound, kind),
        );
    }

    pub unsafe fn AddLowerBound(this: *mut Self, bound: *mut Node, kind: InductionVariable_ConstraintKind) {
        if FlagValues::trace_turbo_loop.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                op_shl_StdoutStream_Node_0(
                    op_shl_i8_array_ref::<StdoutStream, 4>(
                        op_shl_u32_ref::<StdoutStream>(
                            op_shl_i8_array_ref::<StdoutStream, 8>(
                                op_shl_u32_ref::<StdoutStream>(
                                    op_shl_i8_array_ref::<StdoutStream, 21>(
                                        t_1.live(),
                                        c"New lower bound for ".as_ptr() as *const [i8; 21],
                                    ),
                                    Node::id(Self::phi(this)),
                                ),
                                c" (loop ".as_ptr() as *const [i8; 8],
                            ),
                            Node::id(NodeProperties::GetControlInput(Self::phi(this), 0)),
                        ),
                        c"): ".as_ptr() as *const [i8; 4],
                    ),
                    bound,
                );
            }
        }
        ZoneVector::<InductionVariable_Bound>::internal_push_back_T_ed28d(
            &raw mut (*this).lower_bounds_,
            &mut InductionVariable_Bound::new(bound, kind),
        );
    }
}

impl LoopVariableOptimizer {
    pub unsafe fn VisitBackedge(this: *mut Self, from: *mut Node, loop_: *mut Node) {
        if Operator::ControlInputCount(Node::op(loop_)) != 2 {
            return;
        }
        // Go through the constraints, and update the induction variables in
        // this loop if they are involved in the constraint.
        let range_1 =
            NodeAuxData::<FunctionalList<LoopVariableOptimizer_Constraint>>::compiler_Get_Node_ptr_const_97646(
                &raw const (*this).limits_,
                from,
            );
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let constraint = *begin_1.op_deref();
            if Node::opcode(constraint.left) == IrOpcode::kPhi
                && NodeProperties::GetControlInput(constraint.left, 0) == loop_
            {
                let var = map_i32_3f10::__Cr_find_i32_ref_c8631(
                    &raw mut (*this).induction_vars_.base,
                    &(Node::id(constraint.left) as i32),
                );
                if __Cr_op_ne_T_T_c0603::<i32, *mut InductionVariable, __tree_node_3004>(
                    var,
                    map_i32_3f10::end(&raw mut (*this).induction_vars_.base),
                ) {
                    InductionVariable::AddUpperBound(
                        (*__map_iterator::<__tree_iterator_d127>::__Cr_op_arrow_const_f7497(&raw const var)).second,
                        constraint.right,
                        constraint.kind,
                    );
                }
            }
            if Node::opcode(constraint.right) == IrOpcode::kPhi
                && NodeProperties::GetControlInput(constraint.right, 0) == loop_
            {
                let var = map_i32_3f10::__Cr_find_i32_ref_c8631(
                    &raw mut (*this).induction_vars_.base,
                    &(Node::id(constraint.right) as i32),
                );
                if __Cr_op_ne_T_T_c0603::<i32, *mut InductionVariable, __tree_node_3004>(
                    var,
                    map_i32_3f10::end(&raw mut (*this).induction_vars_.base),
                ) {
                    InductionVariable::AddLowerBound(
                        (*__map_iterator::<__tree_iterator_d127>::__Cr_op_arrow_const_f7497(&raw const var)).second,
                        constraint.left,
                        constraint.kind,
                    );
                }
            }
            FunctionalList_iterator::<LoopVariableOptimizer_Constraint>::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn VisitNode(this: *mut Self, node: *mut Node) {
        match Node::opcode(node) {
            IrOpcode::kMerge => {
                Self::VisitMerge(this, node);
            }
            IrOpcode::kLoop => {
                Self::VisitLoop(this, node);
            }
            IrOpcode::kIfFalse => {
                Self::VisitIf(this, node, false);
            }
            IrOpcode::kIfTrue => {
                Self::VisitIf(this, node, true);
            }
            IrOpcode::kStart => {
                Self::VisitStart(this, node);
            }
            IrOpcode::kLoopExit => {
                Self::VisitLoopExit(this, node);
            }
            _ => {
                Self::VisitOtherControl(this, node);
            }
        }
    }

    pub unsafe fn VisitMerge(this: *mut Self, node: *mut Node) {
        // Merge the limits of all incoming edges.
        let mut merged =
            NodeAuxData::<FunctionalList<LoopVariableOptimizer_Constraint>>::compiler_Get_Node_ptr_const_97646(
                &raw const (*this).limits_,
                Node::InputAt(node, 0),
            );
        let mut i: i32 = 1;
        while i < Node::InputCount(node) {
            FunctionalList::<LoopVariableOptimizer_Constraint>::ResetToCommonAncestor(
                &raw mut merged,
                NodeAuxData::<FunctionalList<LoopVariableOptimizer_Constraint>>::compiler_Get_Node_ptr_const_97646(
                    &raw const (*this).limits_,
                    Node::InputAt(node, i),
                ),
            );
            i = i.wrapping_add(1);
        }
        NodeAuxData::<FunctionalList<LoopVariableOptimizer_Constraint>>::Set_Node_ptr_FunctionalList_Constraint_ref(
            &raw mut (*this).limits_,
            node,
            &raw const merged,
        );
    }

    pub unsafe fn VisitLoop(this: *mut Self, node: *mut Node) {
        Self::DetectInductionVariables(this, node);
        // Conservatively take the limits from the loop entry here.
        Self::TakeConditionsFromFirstControl(this, node);
    }

    pub unsafe fn VisitIf(this: *mut Self, node: *mut Node, polarity: bool) {
        let branch = Node::InputAt(node, 0);
        let cond = Node::InputAt(branch, 0);
        let mut limits =
            NodeAuxData::<FunctionalList<LoopVariableOptimizer_Constraint>>::compiler_Get_Node_ptr_const_97646(
                &raw const (*this).limits_,
                branch,
            );
        // Normalize to less than comparison.
        match Node::opcode(cond) {
            IrOpcode::kJSLessThan | IrOpcode::kNumberLessThan | IrOpcode::kSpeculativeNumberLessThan => {
                Self::AddCmpToLimits(this, &raw mut limits, cond, InductionVariable::kStrict, polarity);
            }
            IrOpcode::kJSGreaterThan => {
                Self::AddCmpToLimits(this, &raw mut limits, cond, InductionVariable::kNonStrict, !polarity);
            }
            IrOpcode::kJSLessThanOrEqual
            | IrOpcode::kNumberLessThanOrEqual
            | IrOpcode::kSpeculativeNumberLessThanOrEqual => {
                Self::AddCmpToLimits(this, &raw mut limits, cond, InductionVariable::kNonStrict, polarity);
            }
            IrOpcode::kJSGreaterThanOrEqual => {
                Self::AddCmpToLimits(this, &raw mut limits, cond, InductionVariable::kStrict, !polarity);
            }
            _ => {}
        }
        NodeAuxData::<FunctionalList<LoopVariableOptimizer_Constraint>>::Set_Node_ptr_FunctionalList_Constraint_ref(
            &raw mut (*this).limits_,
            node,
            &raw const limits,
        );
    }

    pub unsafe fn AddCmpToLimits(
        this: *mut Self,
        limits: *mut FunctionalList<LoopVariableOptimizer_Constraint>,
        node: *mut Node,
        mut kind: InductionVariable_ConstraintKind,
        polarity: bool,
    ) {
        let left = Node::InputAt(node, 0);
        let right = Node::InputAt(node, 1);
        if !Self::FindInductionVariable(this, left).is_null() || !Self::FindInductionVariable(this, right).is_null() {
            if polarity {
                FunctionalList::<LoopVariableOptimizer_Constraint>::PushFront(
                    limits,
                    LoopVariableOptimizer_Constraint { left, kind, right },
                    Self::zone(this),
                );
            } else {
                kind = if kind == InductionVariable::kStrict {
                    InductionVariable::kNonStrict
                } else {
                    InductionVariable::kStrict
                };
                FunctionalList::<LoopVariableOptimizer_Constraint>::PushFront(
                    limits,
                    LoopVariableOptimizer_Constraint { left: right, kind, right: left },
                    Self::zone(this),
                );
            }
        }
    }

    pub unsafe fn VisitStart(this: *mut Self, node: *mut Node) {
        NodeAuxData::<FunctionalList<LoopVariableOptimizer_Constraint>>::Set_Node_ptr_FunctionalList_Constraint_ref(
            &raw mut (*this).limits_,
            node,
            &FunctionalList::<LoopVariableOptimizer_Constraint>::new(),
        );
    }

    pub unsafe fn VisitLoopExit(this: *mut Self, node: *mut Node) { Self::TakeConditionsFromFirstControl(this, node); }

    pub unsafe fn VisitOtherControl(this: *mut Self, node: *mut Node) {
        Self::TakeConditionsFromFirstControl(this, node);
    }

    pub unsafe fn TakeConditionsFromFirstControl(this: *mut Self, node: *mut Node) {
        NodeAuxData::<FunctionalList<LoopVariableOptimizer_Constraint>>::Set_Node_ptr_FunctionalList_Constraint_ref(
            &raw mut (*this).limits_,
            node,
            &NodeAuxData::<FunctionalList<LoopVariableOptimizer_Constraint>>::compiler_Get_Node_ptr_const_97646(
                &raw const (*this).limits_,
                NodeProperties::GetControlInput(node, 0),
            ),
        );
    }

    pub unsafe fn FindInductionVariable(this: *mut Self, node: *mut Node) -> *const InductionVariable {
        let var =
            map_i32_3f10::__Cr_find_i32_ref_c8631(&raw mut (*this).induction_vars_.base, &(Node::id(node) as i32));
        if __Cr_op_ne_T_T_c0603::<i32, *mut InductionVariable, __tree_node_3004>(
            var,
            map_i32_3f10::end(&raw mut (*this).induction_vars_.base),
        ) {
            return (*__map_iterator::<__tree_iterator_d127>::__Cr_op_arrow_const_f7497(&raw const var)).second;
        }
        std::ptr::null::<InductionVariable>()
    }

    pub unsafe fn TryGetInductionVariable(this: *mut Self, phi: *mut Node) -> *mut InductionVariable {
        let loop_ = NodeProperties::GetControlInput(phi, 0);
        let initial = Node::InputAt(phi, 0);
        let arith = Node::InputAt(phi, 1);
        let arithmeticType: InductionVariable_ArithmeticType = if Node::opcode(arith) == IrOpcode::kJSAdd
            || Node::opcode(arith) == IrOpcode::kNumberAdd
            || Node::opcode(arith) == IrOpcode::kSpeculativeNumberAdd
            || Node::opcode(arith) == IrOpcode::kSpeculativeAdditiveSafeIntegerAdd
            || Node::opcode(arith) == IrOpcode::kSpeculativeSmallIntegerAdd
        {
            InductionVariable::kAddition
        } else if Node::opcode(arith) == IrOpcode::kJSSubtract
            || Node::opcode(arith) == IrOpcode::kNumberSubtract
            || Node::opcode(arith) == IrOpcode::kSpeculativeNumberSubtract
            || Node::opcode(arith) == IrOpcode::kSpeculativeAdditiveSafeIntegerSubtract
            || Node::opcode(arith) == IrOpcode::kSpeculativeSmallIntegerSubtract
        {
            InductionVariable::kSubtraction
        } else {
            return std::ptr::null_mut::<InductionVariable>();
        };
        // We allow a few additional conversions on the lhs of the arithmetic
        // operation. This needs to be kept in sync with the corresponding code in
        // {Typer::Visitor::InductionVariablePhiTypeIsPrefixedPoint}.
        // TODO(jarin) Support both sides.
        let mut input = Node::InputAt(arith, 0);
        if Node::opcode(input) == IrOpcode::kSpeculativeToNumber
            || Node::opcode(input) == IrOpcode::kJSToNumber
            || Node::opcode(input) == IrOpcode::kJSToNumberConvertBigInt
        {
            input = Node::InputAt(input, 0);
        }
        if input != phi {
            return std::ptr::null_mut::<InductionVariable>();
        }
        let mut effect_phi: *mut Node = std::ptr::null_mut::<Node>();
        let range_1 = Node::uses(loop_);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let use_ = begin_1.op_deref();
            if Node::opcode(use_) == IrOpcode::kEffectPhi {
                effect_phi = use_;
            }
            Node_Uses_const_iterator::op_inc(&raw mut begin_1);
        }
        if effect_phi.is_null() {
            return std::ptr::null_mut::<InductionVariable>();
        }
        let incr = Node::InputAt(arith, 1);
        Zone::internal_New_T_102_41a51::<InductionVariable>(
            Self::zone(this),
            InductionVariable::new(phi, effect_phi, arith, incr, initial, Self::zone(this), arithmeticType),
        )
    }

    pub unsafe fn DetectInductionVariables(this: *mut Self, loop_: *mut Node) {
        if Operator::ControlInputCount(Node::op(loop_)) != 2 {
            return;
        }
        if FlagValues::trace_turbo_loop.to_bool() {
            PrintF(c"Loop variables for loop %i:".as_ptr(), rt::va!(Node::id(loop_)));
        }
        let range_1 = Node::use_edges(loop_);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let edge = begin_1.op_deref();
            if NodeProperties::IsControlEdge(edge) && Node::opcode(edge.from()) == IrOpcode::kPhi {
                let phi = edge.from();
                let induction_var = Self::TryGetInductionVariable(this, phi);
                if !induction_var.is_null() {
                    *map_i32_3f10::__Cr_op_index_i32_ref_9a5ea(
                        &raw mut (*this).induction_vars_.base,
                        &mut (Node::id(phi) as i32),
                    ) = induction_var;
                    if FlagValues::trace_turbo_loop.to_bool() {
                        PrintF(c" %i".as_ptr(), rt::va!(Node::id(InductionVariable::phi(induction_var))));
                    }
                }
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
        if FlagValues::trace_turbo_loop.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
    }

    pub unsafe fn ChangeToInductionVariablePhis(this: *mut Self) {
        let mut begin_1 = map_i32_3f10::begin(&raw mut (*this).induction_vars_.base);
        let end_1 = map_i32_3f10::end(&raw mut (*this).induction_vars_.base);
        while __Cr_op_ne_T_T_c0603::<i32, *mut InductionVariable, __tree_node_3004>(begin_1, end_1) {
            'next: {
                let entry = *__map_iterator::<__tree_iterator_d127>::__Cr_op_deref_const_c8ca7(&raw const begin_1);
                // It only make sense to analyze the induction variables if
                // there is a bound.
                let induction_var = entry.second;
                if ZoneVector::<InductionVariable_Bound>::empty(InductionVariable::upper_bounds(induction_var))
                    && ZoneVector::<InductionVariable_Bound>::empty(InductionVariable::lower_bounds(induction_var))
                {
                    break 'next;
                }
                // Insert the increment value to the value inputs.
                Node::InsertInput(
                    InductionVariable::phi(induction_var),
                    TFGraph::zone(Self::graph(this)),
                    Node::InputCount(InductionVariable::phi(induction_var)).wrapping_sub(1),
                    InductionVariable::increment(induction_var),
                );
                // Insert the bound inputs to the value inputs.
                let range_2 = InductionVariable::lower_bounds(induction_var);
                for bound in rt::values(
                    ZoneVector::<InductionVariable_Bound>::begin_const(range_2),
                    ZoneVector::<InductionVariable_Bound>::end_const(range_2),
                ) {
                    Node::InsertInput(
                        InductionVariable::phi(induction_var),
                        TFGraph::zone(Self::graph(this)),
                        Node::InputCount(InductionVariable::phi(induction_var)).wrapping_sub(1),
                        bound.bound,
                    );
                }
                let range_3 = InductionVariable::upper_bounds(induction_var);
                for bound in rt::values(
                    ZoneVector::<InductionVariable_Bound>::begin_const(range_3),
                    ZoneVector::<InductionVariable_Bound>::end_const(range_3),
                ) {
                    Node::InsertInput(
                        InductionVariable::phi(induction_var),
                        TFGraph::zone(Self::graph(this)),
                        Node::InputCount(InductionVariable::phi(induction_var)).wrapping_sub(1),
                        bound.bound,
                    );
                }
                NodeProperties::ChangeOp(
                    InductionVariable::phi(induction_var),
                    CommonOperatorBuilder::InductionVariablePhi(
                        Self::common(this),
                        Node::InputCount(InductionVariable::phi(induction_var)).wrapping_sub(1),
                    ),
                );
            }
            __map_iterator::<__tree_iterator_d127>::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn ChangeToPhisAndInsertGuards(this: *mut Self) {
        let mut begin_1 = map_i32_3f10::begin(&raw mut (*this).induction_vars_.base);
        let end_1 = map_i32_3f10::end(&raw mut (*this).induction_vars_.base);
        while __Cr_op_ne_T_T_c0603::<i32, *mut InductionVariable, __tree_node_3004>(begin_1, end_1) {
            let entry = *__map_iterator::<__tree_iterator_d127>::__Cr_op_deref_const_c8ca7(&raw const begin_1);
            let induction_var = entry.second;
            if Node::opcode(InductionVariable::phi(induction_var)) == IrOpcode::kInductionVariablePhi {
                // Turn the induction variable phi back to normal phi.
                let value_count: i32 = 2;
                let control = NodeProperties::GetControlInput(InductionVariable::phi(induction_var), 0);
                Node::TrimInputCount(InductionVariable::phi(induction_var), value_count.wrapping_add(1));
                Node::ReplaceInput(InductionVariable::phi(induction_var), value_count, control);
                NodeProperties::ChangeOp(
                    InductionVariable::phi(induction_var),
                    CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, value_count),
                );
                // If the backedge is not a subtype of the phi's type, we insert a sigma
                // to get the typing right.
                let backedge_value = Node::InputAt(InductionVariable::phi(induction_var), 1);
                let backedge_type = NodeProperties::GetType(backedge_value);
                let phi_type = NodeProperties::GetType(InductionVariable::phi(induction_var));
                if !Type::Is(&raw const backedge_type, phi_type) {
                    let loop_ = NodeProperties::GetControlInput(InductionVariable::phi(induction_var), 0);
                    let backedge_control = Node::InputAt(loop_, 1);
                    let backedge_effect =
                        NodeProperties::GetEffectInput(InductionVariable::effect_phi(induction_var), 1);
                    let rename = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::TypeGuard(Self::common(this), phi_type),
                        backedge_value,
                        backedge_effect,
                        backedge_control,
                    );
                    Node::ReplaceInput(InductionVariable::effect_phi(induction_var), 1, rename);
                    Node::ReplaceInput(InductionVariable::phi(induction_var), 1, rename);
                }
            }
            __map_iterator::<__tree_iterator_d127>::op_inc(&raw mut begin_1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InductionVariable {
    pub phi_: *mut Node,
    pub effect_phi_: *mut Node,
    pub arith_: *mut Node,
    pub increment_: *mut Node,
    pub init_value_: *mut Node,
    pub lower_bounds_: ZoneVector<InductionVariable_Bound>,
    pub upper_bounds_: ZoneVector<InductionVariable_Bound>,
    pub arithmeticType_: InductionVariable_ArithmeticType,
}

impl InductionVariable {
    #[inline]
    pub unsafe fn phi(this: *const Self) -> *mut Node { (*this).phi_ }

    #[inline]
    pub unsafe fn effect_phi(this: *const Self) -> *mut Node { (*this).effect_phi_ }

    #[inline]
    pub unsafe fn increment(this: *const Self) -> *mut Node { (*this).increment_ }
}

pub type InductionVariable_ConstraintKind = u32;
impl InductionVariable {
    pub const kStrict: InductionVariable_ConstraintKind = 0;
    pub const kNonStrict: InductionVariable_ConstraintKind = 1;
}

pub type InductionVariable_ArithmeticType = u32;
impl InductionVariable {
    pub const kAddition: InductionVariable_ArithmeticType = 0;
    pub const kSubtraction: InductionVariable_ArithmeticType = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InductionVariable_Bound {
    pub bound: *mut Node,
    pub kind: InductionVariable_ConstraintKind,
}

impl InductionVariable_Bound {
    #[inline]
    pub unsafe fn new(bound: *mut Node, kind: InductionVariable_ConstraintKind) -> Self { Self { bound, kind } }
}

impl InductionVariable {
    #[inline]
    pub unsafe fn lower_bounds(this: *mut Self) -> *const ZoneVector<InductionVariable_Bound> {
        &raw const (*this).lower_bounds_
    }

    #[inline]
    pub unsafe fn upper_bounds(this: *mut Self) -> *const ZoneVector<InductionVariable_Bound> {
        &raw const (*this).upper_bounds_
    }

    #[inline]
    pub unsafe fn Type(this: *mut Self) -> InductionVariable_ArithmeticType { (*this).arithmeticType_ }

    #[inline]
    pub unsafe fn new(
        phi: *mut Node,
        effect_phi: *mut Node,
        arith: *mut Node,
        increment: *mut Node,
        init_value: *mut Node,
        zone: *mut Zone,
        arithmeticType: InductionVariable_ArithmeticType,
    ) -> Self {
        Self {
            phi_: phi,
            effect_phi_: effect_phi,
            arith_: arith,
            increment_: increment,
            init_value_: init_value,
            lower_bounds_: ZoneVector::<InductionVariable_Bound>::new(zone),
            upper_bounds_: ZoneVector::<InductionVariable_Bound>::new(zone),
            arithmeticType_: arithmeticType,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopVariableOptimizer {
    pub kAssumedLoopEntryIndex: i32,
    pub kFirstBackedge: i32,
    pub graph_: *mut TFGraph,
    pub common_: *mut CommonOperatorBuilder,
    pub zone_: *mut Zone,
    pub limits_: NodeAuxData<FunctionalList<LoopVariableOptimizer_Constraint>>,
    pub reduced_: NodeAuxData<bool>,
    pub induction_vars_: internal_ZoneMap_b5bd3<i32, *mut InductionVariable>,
}

impl rt::Destroy for LoopVariableOptimizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoopVariableOptimizer) { LoopVariableOptimizer::dtor(this) }
}

impl LoopVariableOptimizer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <internal_ZoneMap_b5bd3<i32, *mut InductionVariable>>::dtor(&raw mut (*this).induction_vars_);
    }

    #[inline]
    pub unsafe fn induction_variables(this: *mut Self) -> *const internal_ZoneMap_b5bd3<i32, *mut InductionVariable> {
        &raw const (*this).induction_vars_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopVariableOptimizer_Constraint {
    pub left: *mut Node,
    pub kind: InductionVariable_ConstraintKind,
    pub right: *mut Node,
}

impl LoopVariableOptimizer_Constraint {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool {
        (*this).left != (*other).left || (*this).kind != (*other).kind || (*this).right != (*other).right
    }
}

impl LoopVariableOptimizer {
    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph { (*this).graph_ }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder { (*this).common_ }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone_ }
}
