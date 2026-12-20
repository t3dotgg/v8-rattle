// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/loop-variable-optimizer.cc, src/compiler/loop-variable-optimizer.h

use crate::lib::map::{MapInductionVariable, __map_iterator, ne};
use crate::lib::ostream::{basic_ostream, shl, shl_3, shl_4};
use crate::lib::queue::QueueNodePtrZoneDeque;
use crate::lib::tree::{TreeIteratorInductionVariable, TreeNodeInductionVariable};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::branch_elimination::Ne;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::functional_list::{FunctionalList, FunctionalListIterator};
use crate::src::compiler::node::{Node, UseEdgesIterator, UsesConstIterator};
use crate::src::compiler::node_aux_data::NodeAuxData;
use crate::src::compiler::node_marker::NodeMarker;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::lib::ostream::endl;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::print_f;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneMap, ZoneQueue, ZoneVector};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InductionVariable {
    pub phi: *mut Node,
    pub effect_phi: *mut Node,
    pub arith: *mut Node,
    pub increment: *mut Node,
    pub init_value: *mut Node,
    pub lower_bounds: ZoneVector<InductionVariableBound>,
    pub upper_bounds: ZoneVector<InductionVariableBound>,
    pub arithmetic_type: ArithmeticType,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConstraintKind {
    Strict,
    NonStrict,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArithmeticType {
    Addition,
    Subtraction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InductionVariableBound {
    pub bound: *mut Node,
    pub kind: ConstraintKind,
}

impl InductionVariableBound {
    #[inline]
    pub unsafe fn new(bound: *mut Node, kind: ConstraintKind) -> Self { Self { bound, kind } }
}

impl InductionVariable {
    #[inline]
    pub unsafe fn phi(this: *const Self) -> *mut Node { (*this).phi }

    #[inline]
    pub unsafe fn effect_phi(this: *const Self) -> *mut Node { (*this).effect_phi }

    #[inline]
    pub unsafe fn increment(this: *const Self) -> *mut Node { (*this).increment }

    #[inline]
    pub unsafe fn lower_bounds(this: *mut Self) -> *const ZoneVector<InductionVariableBound> {
        &raw const (*this).lower_bounds
    }

    #[inline]
    pub unsafe fn upper_bounds(this: *mut Self) -> *const ZoneVector<InductionVariableBound> {
        &raw const (*this).upper_bounds
    }

    #[inline]
    pub unsafe fn type_(this: *mut Self) -> ArithmeticType { (*this).arithmetic_type }

    #[inline]
    pub unsafe fn new(
        phi: *mut Node,
        effect_phi: *mut Node,
        arith: *mut Node,
        increment: *mut Node,
        init_value: *mut Node,
        zone: *mut Zone,
        arithmetic_type: ArithmeticType,
    ) -> Self {
        Self {
            phi,
            effect_phi,
            arith,
            increment,
            init_value,
            lower_bounds: ZoneVector::<InductionVariableBound>::new(zone),
            upper_bounds: ZoneVector::<InductionVariableBound>::new(zone),
            arithmetic_type,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopVariableOptimizer {
    pub assumed_loop_entry_index: i32,
    pub first_backedge: i32,
    pub graph: *mut TFGraph,
    pub common: *mut CommonOperatorBuilder,
    pub zone: *mut Zone,
    pub limits: NodeAuxData<FunctionalList<LoopVariableOptimizerConstraint>>,
    pub reduced: NodeAuxData<bool>,
    pub induction_vars: ZoneMap<i32, *mut InductionVariable>,
}

impl LoopVariableOptimizer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <ZoneMap<i32, *mut InductionVariable>>::destroy(&raw mut (*this).induction_vars);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopVariableOptimizerConstraint {
    pub left: *mut Node,
    pub kind: ConstraintKind,
    pub right: *mut Node,
}

impl LoopVariableOptimizerConstraint {
    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool {
        (*this).left != (*other).left || (*this).kind != (*other).kind || (*this).right != (*other).right
    }
}

impl LoopVariableOptimizer {
    #[inline]
    pub unsafe fn induction_variables(this: *mut Self) -> *const ZoneMap<i32, *mut InductionVariable> {
        &raw const (*this).induction_vars
    }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph { (*this).graph }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder { (*this).common }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone }
}

impl rt::Destroy for LoopVariableOptimizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoopVariableOptimizer) { LoopVariableOptimizer::destroy(this) }
}

impl Ne for LoopVariableOptimizerConstraint {
    #[inline(always)]
    unsafe fn ne(this: *const Self, other: *const Self) -> bool { LoopVariableOptimizerConstraint::ne(this, other) }
}

impl LoopVariableOptimizer {
    pub unsafe fn construct(this: *mut Self, graph: *mut TFGraph, common: *mut CommonOperatorBuilder, zone: *mut Zone) {
        (*this).assumed_loop_entry_index = 0;
        (*this).first_backedge = 1;
        (*this).graph = graph;
        (*this).common = common;
        (*this).zone = zone;
        (*this).limits = NodeAuxData::<FunctionalList<LoopVariableOptimizerConstraint>>::with_initial_size(
            TFGraph::node_count(graph),
            zone,
        );
        (*this).reduced = NodeAuxData::<bool>::with_initial_size_bool(TFGraph::node_count(graph), zone);
        <ZoneMap<i32, *mut InductionVariable>>::construct(&raw mut (*this).induction_vars, zone);
    }

    pub unsafe fn run(this: *mut Self) {
        rt::scoped!(ZoneQueue<*mut Node>, queue = ZoneQueue::<*mut Node>::new(Self::zone(this)));
        QueueNodePtrZoneDeque::push_move_move::<64>(&raw mut queue.base, &mut TFGraph::start(Self::graph(this)));
        rt::local!(queued = NodeMarker::<bool>::construct(Self::graph(this), 2));
        while !QueueNodePtrZoneDeque::empty_2(&raw const queue.base) {
            let node = *QueueNodePtrZoneDeque::front_2(&raw mut queue.base);
            QueueNodePtrZoneDeque::pop::<64>(&raw mut queue.base);
            NodeMarker::<bool>::set(queued, node, false);
            let mut all_inputs_visited = true;
            let inputs_end: i32 = if matches!(Node::opcode(node), IrOpcodeValue::Loop) {
                (*this).first_backedge
            } else {
                Operator::control_input_count(Node::op(node))
            };
            for i in 0..inputs_end {
                if !NodeAuxData::<bool>::get(&raw const (*this).reduced, NodeProperties::get_control_input(node, i)) {
                    all_inputs_visited = false;
                    break;
                }
            }
            if !all_inputs_visited {
                continue;
            }
            Self::visit_node(this, node);
            NodeAuxData::<bool>::set(&raw mut (*this).reduced, node, &true);
            // Queue control outputs.
            let range = Node::use_edges(node);
            let mut begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let edge = begin.deref();
                if NodeProperties::is_control_edge(edge) && Operator::control_output_count(Node::op(edge.from())) > 0 {
                    let use_ = edge.from();
                    if matches!(Node::opcode(use_), IrOpcodeValue::Loop)
                        && edge.index() != (*this).assumed_loop_entry_index
                    {
                        Self::visit_backedge(this, node, use_);
                    } else if !NodeMarker::<bool>::get(queued, use_) {
                        QueueNodePtrZoneDeque::push(&raw mut queue.base, &raw const use_);
                        NodeMarker::<bool>::set(queued, use_, true);
                    }
                }
                UseEdgesIterator::inc(&raw mut begin);
            }
        }
    }
}

impl InductionVariable {
    pub unsafe fn add_upper_bound(this: *mut Self, bound: *mut Node, kind: ConstraintKind) {
        if FlagValues::TRACE_TURBO_LOOP.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl_4::<StdoutStream, *const Node>(
                        shl::<StdoutStream, 4>(
                            shl_3::<StdoutStream, u32>(
                                shl::<StdoutStream, 8>(
                                    shl_3::<StdoutStream, u32>(
                                        shl::<StdoutStream, 21>(t.live(), rt::literal(b"New upper bound for \0")),
                                        Node::id(Self::phi(this)),
                                    ),
                                    rt::literal(b" (loop \0"),
                                ),
                                Node::id(NodeProperties::get_control_input(Self::phi(this), 0)),
                            ),
                            rt::literal(b"): \0"),
                        ),
                        bound,
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
        ZoneVector::<InductionVariableBound>::push_back_move(
            &raw mut (*this).upper_bounds,
            &mut InductionVariableBound::new(bound, kind),
        );
    }

    pub unsafe fn add_lower_bound(this: *mut Self, bound: *mut Node, kind: ConstraintKind) {
        if FlagValues::TRACE_TURBO_LOOP.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl_4::<StdoutStream, *const Node>(
                    shl::<StdoutStream, 4>(
                        shl_3::<StdoutStream, u32>(
                            shl::<StdoutStream, 8>(
                                shl_3::<StdoutStream, u32>(
                                    shl::<StdoutStream, 21>(t.live(), rt::literal(b"New lower bound for \0")),
                                    Node::id(Self::phi(this)),
                                ),
                                rt::literal(b" (loop \0"),
                            ),
                            Node::id(NodeProperties::get_control_input(Self::phi(this), 0)),
                        ),
                        rt::literal(b"): \0"),
                    ),
                    bound,
                );
            }
        }
        ZoneVector::<InductionVariableBound>::push_back_move(
            &raw mut (*this).lower_bounds,
            &mut InductionVariableBound::new(bound, kind),
        );
    }
}

impl LoopVariableOptimizer {
    pub unsafe fn visit_backedge(this: *mut Self, from: *mut Node, loop_: *mut Node) {
        if Operator::control_input_count(Node::op(loop_)) != 2 {
            return;
        }
        // Go through the constraints, and update the induction variables in
        // this loop if they are involved in the constraint.
        let range =
            NodeAuxData::<FunctionalList<LoopVariableOptimizerConstraint>>::get(&raw const (*this).limits, from);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let constraint = *begin.deref();
            if matches!(Node::opcode(constraint.left), IrOpcodeValue::Phi)
                && NodeProperties::get_control_input(constraint.left, 0) == loop_
            {
                let var = MapInductionVariable::find(
                    &raw mut (*this).induction_vars.base,
                    &(Node::id(constraint.left) as i32),
                );
                if ne::<i32, *mut InductionVariable, TreeNodeInductionVariable>(
                    var,
                    MapInductionVariable::end(&raw mut (*this).induction_vars.base),
                ) {
                    InductionVariable::add_upper_bound(
                        (*__map_iterator::<TreeIteratorInductionVariable>::arrow(&raw const var)).second,
                        constraint.right,
                        constraint.kind,
                    );
                }
            }
            if matches!(Node::opcode(constraint.right), IrOpcodeValue::Phi)
                && NodeProperties::get_control_input(constraint.right, 0) == loop_
            {
                let var = MapInductionVariable::find(
                    &raw mut (*this).induction_vars.base,
                    &(Node::id(constraint.right) as i32),
                );
                if ne::<i32, *mut InductionVariable, TreeNodeInductionVariable>(
                    var,
                    MapInductionVariable::end(&raw mut (*this).induction_vars.base),
                ) {
                    InductionVariable::add_lower_bound(
                        (*__map_iterator::<TreeIteratorInductionVariable>::arrow(&raw const var)).second,
                        constraint.left,
                        constraint.kind,
                    );
                }
            }
            FunctionalListIterator::<LoopVariableOptimizerConstraint>::inc(&raw mut begin);
        }
    }

    pub unsafe fn visit_node(this: *mut Self, node: *mut Node) {
        match Node::opcode(node) {
            IrOpcodeValue::Merge => {
                Self::visit_merge(this, node);
            }
            IrOpcodeValue::Loop => {
                Self::visit_loop(this, node);
            }
            IrOpcodeValue::IfFalse => {
                Self::visit_if(this, node, false);
            }
            IrOpcodeValue::IfTrue => {
                Self::visit_if(this, node, true);
            }
            IrOpcodeValue::Start => {
                Self::visit_start(this, node);
            }
            IrOpcodeValue::LoopExit => {
                Self::visit_loop_exit(this, node);
            }
            _ => {
                Self::visit_other_control(this, node);
            }
        }
    }

    pub unsafe fn visit_merge(this: *mut Self, node: *mut Node) {
        // Merge the limits of all incoming edges.
        let mut merged = NodeAuxData::<FunctionalList<LoopVariableOptimizerConstraint>>::get(
            &raw const (*this).limits,
            Node::input_at(node, 0),
        );
        let mut i: i32 = 1;
        while i < Node::input_count(node) {
            FunctionalList::<LoopVariableOptimizerConstraint>::reset_to_common_ancestor(
                &raw mut merged,
                NodeAuxData::<FunctionalList<LoopVariableOptimizerConstraint>>::get(
                    &raw const (*this).limits,
                    Node::input_at(node, i),
                ),
            );
            i += 1;
        }
        NodeAuxData::<FunctionalList<LoopVariableOptimizerConstraint>>::set(
            &raw mut (*this).limits,
            node,
            &raw const merged,
        );
    }

    pub unsafe fn visit_loop(this: *mut Self, node: *mut Node) {
        Self::detect_induction_variables(this, node);
        // Conservatively take the limits from the loop entry here.
        Self::take_conditions_from_first_control(this, node);
    }

    pub unsafe fn visit_if(this: *mut Self, node: *mut Node, polarity: bool) {
        let branch = Node::input_at(node, 0);
        let cond = Node::input_at(branch, 0);
        let mut limits =
            NodeAuxData::<FunctionalList<LoopVariableOptimizerConstraint>>::get(&raw const (*this).limits, branch);
        // Normalize to less than comparison.
        match Node::opcode(cond) {
            IrOpcodeValue::JSLessThan | IrOpcodeValue::NumberLessThan | IrOpcodeValue::SpeculativeNumberLessThan => {
                Self::add_cmp_to_limits(this, &raw mut limits, cond, ConstraintKind::Strict, polarity);
            }
            IrOpcodeValue::JSGreaterThan => {
                Self::add_cmp_to_limits(this, &raw mut limits, cond, ConstraintKind::NonStrict, !polarity);
            }
            IrOpcodeValue::JSLessThanOrEqual
            | IrOpcodeValue::NumberLessThanOrEqual
            | IrOpcodeValue::SpeculativeNumberLessThanOrEqual => {
                Self::add_cmp_to_limits(this, &raw mut limits, cond, ConstraintKind::NonStrict, polarity);
            }
            IrOpcodeValue::JSGreaterThanOrEqual => {
                Self::add_cmp_to_limits(this, &raw mut limits, cond, ConstraintKind::Strict, !polarity);
            }
            _ => {}
        }
        NodeAuxData::<FunctionalList<LoopVariableOptimizerConstraint>>::set(
            &raw mut (*this).limits,
            node,
            &raw const limits,
        );
    }

    pub unsafe fn add_cmp_to_limits(
        this: *mut Self,
        limits: *mut FunctionalList<LoopVariableOptimizerConstraint>,
        node: *mut Node,
        mut kind: ConstraintKind,
        polarity: bool,
    ) {
        let left = Node::input_at(node, 0);
        let right = Node::input_at(node, 1);
        if !Self::find_induction_variable(this, left).is_null() || !Self::find_induction_variable(this, right).is_null()
        {
            if polarity {
                FunctionalList::<LoopVariableOptimizerConstraint>::push_front(
                    limits,
                    LoopVariableOptimizerConstraint { left, kind, right },
                    Self::zone(this),
                );
            } else {
                kind = if matches!(kind, ConstraintKind::Strict) {
                    ConstraintKind::NonStrict
                } else {
                    ConstraintKind::Strict
                };
                FunctionalList::<LoopVariableOptimizerConstraint>::push_front(
                    limits,
                    LoopVariableOptimizerConstraint { left: right, kind, right: left },
                    Self::zone(this),
                );
            }
        }
    }

    pub unsafe fn visit_start(this: *mut Self, node: *mut Node) {
        NodeAuxData::<FunctionalList<LoopVariableOptimizerConstraint>>::set(
            &raw mut (*this).limits,
            node,
            &FunctionalList::<LoopVariableOptimizerConstraint>::new(),
        );
    }

    pub unsafe fn visit_loop_exit(this: *mut Self, node: *mut Node) {
        Self::take_conditions_from_first_control(this, node);
    }

    pub unsafe fn visit_other_control(this: *mut Self, node: *mut Node) {
        Self::take_conditions_from_first_control(this, node);
    }

    pub unsafe fn take_conditions_from_first_control(this: *mut Self, node: *mut Node) {
        NodeAuxData::<FunctionalList<LoopVariableOptimizerConstraint>>::set(
            &raw mut (*this).limits,
            node,
            &NodeAuxData::<FunctionalList<LoopVariableOptimizerConstraint>>::get(
                &raw const (*this).limits,
                NodeProperties::get_control_input(node, 0),
            ),
        );
    }

    pub unsafe fn find_induction_variable(this: *mut Self, node: *mut Node) -> *const InductionVariable {
        let var = MapInductionVariable::find(&raw mut (*this).induction_vars.base, &(Node::id(node) as i32));
        if ne::<i32, *mut InductionVariable, TreeNodeInductionVariable>(
            var,
            MapInductionVariable::end(&raw mut (*this).induction_vars.base),
        ) {
            return (*__map_iterator::<TreeIteratorInductionVariable>::arrow(&raw const var)).second;
        }
        std::ptr::null::<InductionVariable>()
    }

    pub unsafe fn try_get_induction_variable(this: *mut Self, phi: *mut Node) -> *mut InductionVariable {
        let loop_ = NodeProperties::get_control_input(phi, 0);
        let initial = Node::input_at(phi, 0);
        let arith = Node::input_at(phi, 1);
        let mut arithmetic_type = ArithmeticType::Addition;
        if matches!(Node::opcode(arith), IrOpcodeValue::JSAdd)
            || matches!(Node::opcode(arith), IrOpcodeValue::NumberAdd)
            || matches!(Node::opcode(arith), IrOpcodeValue::SpeculativeNumberAdd)
            || matches!(Node::opcode(arith), IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd)
            || matches!(Node::opcode(arith), IrOpcodeValue::SpeculativeSmallIntegerAdd)
        {
            arithmetic_type = ArithmeticType::Addition;
        } else if matches!(Node::opcode(arith), IrOpcodeValue::JSSubtract)
            || matches!(Node::opcode(arith), IrOpcodeValue::NumberSubtract)
            || matches!(Node::opcode(arith), IrOpcodeValue::SpeculativeNumberSubtract)
            || matches!(Node::opcode(arith), IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract)
            || matches!(Node::opcode(arith), IrOpcodeValue::SpeculativeSmallIntegerSubtract)
        {
            arithmetic_type = ArithmeticType::Subtraction;
        } else {
            return std::ptr::null_mut::<InductionVariable>();
        }
        // We allow a few additional conversions on the lhs of the arithmetic
        // operation. This needs to be kept in sync with the corresponding code in
        // {Typer::Visitor::induction_variable_phi_type_is_prefixed_point}.
        // TODO(jarin) Support both sides.
        let mut input = Node::input_at(arith, 0);
        if matches!(Node::opcode(input), IrOpcodeValue::SpeculativeToNumber)
            || matches!(Node::opcode(input), IrOpcodeValue::JSToNumber)
            || matches!(Node::opcode(input), IrOpcodeValue::JSToNumberConvertBigInt)
        {
            input = Node::input_at(input, 0);
        }
        if input != phi {
            return std::ptr::null_mut::<InductionVariable>();
        }
        let mut effect_phi: *mut Node = std::ptr::null_mut::<Node>();
        let range = Node::uses(loop_);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            if matches!(Node::opcode(use_), IrOpcodeValue::EffectPhi) {
                effect_phi = use_;
            }
            UsesConstIterator::inc(&raw mut begin);
        }
        if effect_phi.is_null() {
            return std::ptr::null_mut::<InductionVariable>();
        }
        let incr = Node::input_at(arith, 1);
        Zone::make::<InductionVariable>(
            Self::zone(this),
            InductionVariable::new(phi, effect_phi, arith, incr, initial, Self::zone(this), arithmetic_type),
        )
    }

    pub unsafe fn detect_induction_variables(this: *mut Self, loop_: *mut Node) {
        if Operator::control_input_count(Node::op(loop_)) != 2 {
            return;
        }
        if FlagValues::TRACE_TURBO_LOOP.to_bool() {
            print_f(c"Loop variables for loop %i:".as_ptr(), rt::va!(Node::id(loop_)));
        }
        let range = Node::use_edges(loop_);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let edge = begin.deref();
            if NodeProperties::is_control_edge(edge) && matches!(Node::opcode(edge.from()), IrOpcodeValue::Phi) {
                let phi = edge.from();
                let induction_var = Self::try_get_induction_variable(this, phi);
                if !induction_var.is_null() {
                    *MapInductionVariable::index_move(
                        &raw mut (*this).induction_vars.base,
                        &mut (Node::id(phi) as i32),
                    ) = induction_var;
                    if FlagValues::TRACE_TURBO_LOOP.to_bool() {
                        print_f(c" %i".as_ptr(), rt::va!(Node::id(InductionVariable::phi(induction_var))));
                    }
                }
            }
            UseEdgesIterator::inc(&raw mut begin);
        }
        if FlagValues::TRACE_TURBO_LOOP.to_bool() {
            print_f(c"\n".as_ptr(), rt::va!());
        }
    }

    pub unsafe fn change_to_induction_variable_phis(this: *mut Self) {
        let mut begin = MapInductionVariable::begin(&raw mut (*this).induction_vars.base);
        let end = MapInductionVariable::end(&raw mut (*this).induction_vars.base);
        while ne::<i32, *mut InductionVariable, TreeNodeInductionVariable>(begin, end) {
            'next: {
                let entry = *__map_iterator::<TreeIteratorInductionVariable>::deref(&raw const begin);
                // It only make sense to analyze the induction variables if
                // there is a bound.
                let induction_var = entry.second;
                if ZoneVector::<InductionVariableBound>::empty(InductionVariable::upper_bounds(induction_var))
                    && ZoneVector::<InductionVariableBound>::empty(InductionVariable::lower_bounds(induction_var))
                {
                    break 'next;
                }
                // Insert the increment value to the value inputs.
                Node::insert_input(
                    InductionVariable::phi(induction_var),
                    TFGraph::zone(Self::graph(this)),
                    Node::input_count(InductionVariable::phi(induction_var)).wrapping_sub(1),
                    InductionVariable::increment(induction_var),
                );
                // Insert the bound inputs to the value inputs.
                let range = InductionVariable::lower_bounds(induction_var);
                for bound in rt::values(
                    ZoneVector::<InductionVariableBound>::begin_const(range),
                    ZoneVector::<InductionVariableBound>::end_const(range),
                ) {
                    Node::insert_input(
                        InductionVariable::phi(induction_var),
                        TFGraph::zone(Self::graph(this)),
                        Node::input_count(InductionVariable::phi(induction_var)).wrapping_sub(1),
                        bound.bound,
                    );
                }
                let range_2 = InductionVariable::upper_bounds(induction_var);
                for bound in rt::values(
                    ZoneVector::<InductionVariableBound>::begin_const(range_2),
                    ZoneVector::<InductionVariableBound>::end_const(range_2),
                ) {
                    Node::insert_input(
                        InductionVariable::phi(induction_var),
                        TFGraph::zone(Self::graph(this)),
                        Node::input_count(InductionVariable::phi(induction_var)).wrapping_sub(1),
                        bound.bound,
                    );
                }
                NodeProperties::change_op(
                    InductionVariable::phi(induction_var),
                    CommonOperatorBuilder::induction_variable_phi(
                        Self::common(this),
                        Node::input_count(InductionVariable::phi(induction_var)).wrapping_sub(1),
                    ),
                );
            }
            __map_iterator::<TreeIteratorInductionVariable>::inc(&raw mut begin);
        }
    }

    pub unsafe fn change_to_phis_and_insert_guards(this: *mut Self) {
        let mut begin = MapInductionVariable::begin(&raw mut (*this).induction_vars.base);
        let end = MapInductionVariable::end(&raw mut (*this).induction_vars.base);
        while ne::<i32, *mut InductionVariable, TreeNodeInductionVariable>(begin, end) {
            let entry = *__map_iterator::<TreeIteratorInductionVariable>::deref(&raw const begin);
            let induction_var = entry.second;
            if matches!(Node::opcode(InductionVariable::phi(induction_var)), IrOpcodeValue::InductionVariablePhi) {
                // Turn the induction variable phi back to normal phi.
                let value_count: i32 = 2;
                let control = NodeProperties::get_control_input(InductionVariable::phi(induction_var), 0);
                Node::trim_input_count(InductionVariable::phi(induction_var), value_count + 1);
                Node::replace_input(InductionVariable::phi(induction_var), value_count, control);
                NodeProperties::change_op(
                    InductionVariable::phi(induction_var),
                    CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, value_count),
                );
                // If the backedge is not a subtype of the phi's type, we insert a sigma
                // to get the typing right.
                let backedge_value = Node::input_at(InductionVariable::phi(induction_var), 1);
                let backedge_type = NodeProperties::get_type(backedge_value);
                let phi_type = NodeProperties::get_type(InductionVariable::phi(induction_var));
                if !Type::is(&raw const backedge_type, phi_type) {
                    let loop_ = NodeProperties::get_control_input(InductionVariable::phi(induction_var), 0);
                    let backedge_control = Node::input_at(loop_, 1);
                    let backedge_effect =
                        NodeProperties::get_effect_input(InductionVariable::effect_phi(induction_var), 1);
                    let rename = TFGraph::new_node_node_node_operator_3(
                        Self::graph(this),
                        CommonOperatorBuilder::type_guard(Self::common(this), phi_type),
                        backedge_value,
                        backedge_effect,
                        backedge_control,
                    );
                    Node::replace_input(InductionVariable::effect_phi(induction_var), 1, rename);
                    Node::replace_input(InductionVariable::phi(induction_var), 1, rename);
                }
            }
            __map_iterator::<TreeIteratorInductionVariable>::inc(&raw mut begin);
        }
    }
}
