// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/loop-variable-optimizer.cc, src/compiler/loop-variable-optimizer.h

use crate::lib::map::ne;
use crate::lib::ostream::{ostream, shl, shl_2, shl_3};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::functional_list::FunctionalList;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::NodeAuxData;
use crate::src::compiler::node_marker::NodeMarker;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::printf;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneMap, ZoneQueue, ZoneVector};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::compiler::common_operator::phi_representation_of};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InductionVariable {
    pub phi: Ptr<Node>,
    pub effect_phi: Ptr<Node>,
    pub arith: Ptr<Node>,
    pub increment: Ptr<Node>,
    pub init_value: Ptr<Node>,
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
    pub bound: Ptr<Node>,
    pub kind: ConstraintKind,
}

impl InductionVariableBound {
    #[inline]
    pub unsafe fn new(bound: Ptr<Node>, kind: ConstraintKind) -> Self { Self { bound, kind } }
}

impl InductionVariable {
    #[inline]
    pub unsafe fn phi(&self) -> Ptr<Node> { self.phi }

    #[inline]
    pub unsafe fn effect_phi(&self) -> Ptr<Node> { self.effect_phi }

    #[inline]
    pub unsafe fn increment(&self) -> Ptr<Node> { self.increment }

    #[inline]
    pub unsafe fn lower_bounds(&self) -> Ptr<ZoneVector<InductionVariableBound>> { self.lower_bounds.p() }

    #[inline]
    pub unsafe fn upper_bounds(&self) -> Ptr<ZoneVector<InductionVariableBound>> { self.upper_bounds.p() }

    #[inline]
    pub unsafe fn type_(&self) -> ArithmeticType { self.arithmetic_type }

    #[inline]
    pub unsafe fn new(
        phi: Ptr<Node>,
        effect_phi: Ptr<Node>,
        arith: Ptr<Node>,
        increment: Ptr<Node>,
        init_value: Ptr<Node>,
        zone: Ptr<Zone>,
        arithmetic_type: ArithmeticType,
    ) -> Self {
        Self {
            phi,
            effect_phi,
            arith,
            increment,
            init_value,
            lower_bounds: ZoneVector::new(zone),
            upper_bounds: ZoneVector::new(zone),
            arithmetic_type,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopVariableOptimizer {
    pub assumed_loop_entry_index: i32,
    pub first_backedge: i32,
    pub graph: Ptr<TFGraph>,
    pub common: Ptr<CommonOperatorBuilder>,
    pub zone: Ptr<Zone>,
    pub limits: NodeAuxData<FunctionalList<LoopVariableOptimizerConstraint>>,
    pub reduced: NodeAuxData<bool>,
    pub induction_vars: ZoneMap<i32, Ptr<InductionVariable>>,
}

impl LoopVariableOptimizer {
    #[inline]
    pub unsafe fn destroy(&self) { self.induction_vars.destroy(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopVariableOptimizerConstraint {
    pub left: Ptr<Node>,
    pub kind: ConstraintKind,
    pub right: Ptr<Node>,
}

impl LoopVariableOptimizerConstraint {
    #[inline]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool {
        self.left != other.left || self.kind != other.kind || self.right != other.right
    }
}

impl LoopVariableOptimizer {
    #[inline]
    pub unsafe fn induction_variables(&self) -> Ptr<ZoneMap<i32, Ptr<InductionVariable>>> { self.induction_vars.p() }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.graph }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.common }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }
}

impl rt::Destroy for LoopVariableOptimizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoopVariableOptimizer) { LoopVariableOptimizer::destroy(&*this) }
}

impl LoopVariableOptimizer {
    pub unsafe fn construct(&self, graph: Ptr<TFGraph>, common: Ptr<CommonOperatorBuilder>, zone: Ptr<Zone>) {
        self.m().assumed_loop_entry_index = 0;
        self.m().first_backedge = 1;
        self.m().graph = graph;
        self.m().common = common;
        self.m().zone = zone;
        self.m().limits =
            NodeAuxData::<FunctionalList<LoopVariableOptimizerConstraint>>::with_initial_size(graph.node_count(), zone);
        self.m().reduced = NodeAuxData::<bool>::with_initial_size(graph.node_count(), zone);
        self.induction_vars.construct(zone);
    }

    pub unsafe fn run(&self) {
        rt::scoped!(ZoneQueue<Ptr<Node>>, queue = ZoneQueue::<Ptr<Node>>::new(self.zone()));
        queue.push(Ptr::to(&mut self.graph().start()));
        rt::local!(queued = NodeMarker::<bool>::construct(self.graph(), 2));
        while !queue.empty() {
            let node = *queue.front();
            queue.pop();
            queued.set(node, false);
            // DCHECK(!reduced.Get(node));
            let mut all_inputs_visited = true;
            let inputs_end: i32 = if matches!(node.opcode(), IrOpcodeValue::Loop) {
                self.first_backedge
            } else {
                node.op().control_input_count()
            };
            for i in 0..inputs_end {
                if !self.reduced.get(NodeProperties::get_control_input(node, i)) {
                    all_inputs_visited = false;
                    break;
                }
            }
            if !all_inputs_visited {
                continue;
            }
            self.visit_node(node);
            self.reduced.set(node, Ptr::to(&mut true));
            // Queue control outputs.
            let range = node.use_edges();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let edge = begin.deref();
                if NodeProperties::is_control_edge(edge) && edge.from().op().control_output_count() > 0 {
                    let use_ = edge.from();
                    if matches!(use_.opcode(), IrOpcodeValue::Loop) && edge.index() != self.assumed_loop_entry_index {
                        self.visit_backedge(node, use_);
                    } else if !queued.get(use_) {
                        queue.push_copy(use_.p());
                        queued.set(use_, true);
                    }
                }
                begin.inc();
            }
        }
    }
}

impl InductionVariable {
    pub unsafe fn add_upper_bound(&self, bound: Ptr<Node>, kind: ConstraintKind) {
        if FlagValues::TRACE_TURBO_LOOP.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_3(
                shl::<_, 4>(
                    shl_2(
                        shl::<_, 8>(
                            shl_2(shl::<_, 21>(t, Ptr::new(rt::literal(b"New upper bound for \0"))), self.phi().id()),
                            Ptr::new(rt::literal(b" (loop \0")),
                        ),
                        NodeProperties::get_control_input(self.phi(), 0).id(),
                    ),
                    Ptr::new(rt::literal(b"): \0")),
                ),
                bound,
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        self.upper_bounds.push_back(Ptr::to(&mut InductionVariableBound::new(bound, kind)));
    }

    pub unsafe fn add_lower_bound(&self, bound: Ptr<Node>, kind: ConstraintKind) {
        if FlagValues::TRACE_TURBO_LOOP.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_3(
                shl::<_, 4>(
                    shl_2(
                        shl::<_, 8>(
                            shl_2(shl::<_, 21>(t, Ptr::new(rt::literal(b"New lower bound for \0"))), self.phi().id()),
                            Ptr::new(rt::literal(b" (loop \0")),
                        ),
                        NodeProperties::get_control_input(self.phi(), 0).id(),
                    ),
                    Ptr::new(rt::literal(b"): \0")),
                ),
                bound,
            );
        }
        self.lower_bounds.push_back(Ptr::to(&mut InductionVariableBound::new(bound, kind)));
    }
}

impl LoopVariableOptimizer {
    pub unsafe fn visit_backedge(&self, from: Ptr<Node>, loop_: Ptr<Node>) {
        if loop_.op().control_input_count() != 2 {
            return;
        }
        // Go through the constraints, and update the induction variables in
        // this loop if they are involved in the constraint.
        let range = self.limits.get(from);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let constraint = *begin.deref();
            if matches!(constraint.left.opcode(), IrOpcodeValue::Phi)
                && NodeProperties::get_control_input(constraint.left, 0) == loop_
            {
                let var = self.induction_vars.find_mut(Ptr::to(&mut (constraint.left.id() as i32)));
                if ne(var, self.induction_vars.end_mut()) {
                    var.arrow().second.add_upper_bound(constraint.right, constraint.kind);
                }
            }
            if matches!(constraint.right.opcode(), IrOpcodeValue::Phi)
                && NodeProperties::get_control_input(constraint.right, 0) == loop_
            {
                let var = self.induction_vars.find_mut(Ptr::to(&mut (constraint.right.id() as i32)));
                if ne(var, self.induction_vars.end_mut()) {
                    var.arrow().second.add_lower_bound(constraint.left, constraint.kind);
                }
            }
            begin.inc();
        }
    }

    pub unsafe fn visit_node(&self, node: Ptr<Node>) {
        match node.opcode() {
            IrOpcodeValue::Merge => {
                self.visit_merge(node);
            }
            IrOpcodeValue::Loop => {
                self.visit_loop(node);
            }
            IrOpcodeValue::IfFalse => {
                self.visit_if(node, false);
            }
            IrOpcodeValue::IfTrue => {
                self.visit_if(node, true);
            }
            IrOpcodeValue::Start => {
                self.visit_start(node);
            }
            IrOpcodeValue::LoopExit => {
                self.visit_loop_exit(node);
            }
            _ => {
                self.visit_other_control(node);
            }
        }
    }

    pub unsafe fn visit_merge(&self, node: Ptr<Node>) {
        // Merge the limits of all incoming edges.
        let merged = self.limits.get(node.input_at(0));
        let mut i: i32 = 1;
        while i < node.input_count() {
            merged.reset_to_common_ancestor(self.limits.get(node.input_at(i)));
            i += 1;
        }
        self.limits.set(node, merged.p());
    }

    pub unsafe fn visit_loop(&self, node: Ptr<Node>) {
        self.detect_induction_variables(node);
        // Conservatively take the limits from the loop entry here.
        self.take_conditions_from_first_control(node);
    }

    pub unsafe fn visit_if(&self, node: Ptr<Node>, polarity: bool) {
        let branch = node.input_at(0);
        let cond = branch.input_at(0);
        let mut limits = self.limits.get(branch);
        // Normalize to less than comparison.
        match cond.opcode() {
            IrOpcodeValue::JSLessThan | IrOpcodeValue::NumberLessThan | IrOpcodeValue::SpeculativeNumberLessThan => {
                self.add_cmp_to_limits(limits.p(), cond, ConstraintKind::Strict, polarity);
            }
            IrOpcodeValue::JSGreaterThan => {
                self.add_cmp_to_limits(limits.p(), cond, ConstraintKind::NonStrict, !polarity);
            }
            IrOpcodeValue::JSLessThanOrEqual
            | IrOpcodeValue::NumberLessThanOrEqual
            | IrOpcodeValue::SpeculativeNumberLessThanOrEqual => {
                self.add_cmp_to_limits(limits.p(), cond, ConstraintKind::NonStrict, polarity);
            }
            IrOpcodeValue::JSGreaterThanOrEqual => {
                self.add_cmp_to_limits(limits.p(), cond, ConstraintKind::Strict, !polarity);
            }
            _ => {}
        }
        self.limits.set(node, limits.p());
    }

    pub unsafe fn add_cmp_to_limits(
        &self,
        limits: Ptr<FunctionalList<LoopVariableOptimizerConstraint>>,
        node: Ptr<Node>,
        mut kind: ConstraintKind,
        polarity: bool,
    ) {
        let left = node.input_at(0);
        let right = node.input_at(1);
        if !self.find_induction_variable(left).is_null() || !self.find_induction_variable(right).is_null() {
            if polarity {
                limits.push_front(LoopVariableOptimizerConstraint { left, kind, right }, self.zone());
            } else {
                kind = if matches!(kind, ConstraintKind::Strict) {
                    ConstraintKind::NonStrict
                } else {
                    ConstraintKind::Strict
                };
                limits.push_front(LoopVariableOptimizerConstraint { left: right, kind, right: left }, self.zone());
            }
        }
    }

    pub unsafe fn visit_start(&self, node: Ptr<Node>) {
        self.limits.set(node, Ptr::to(&mut FunctionalList::<LoopVariableOptimizerConstraint>::new()));
    }

    pub unsafe fn visit_loop_exit(&self, node: Ptr<Node>) { self.take_conditions_from_first_control(node); }

    pub unsafe fn visit_other_control(&self, node: Ptr<Node>) {
        rt::dcheck!(1 == node.op().control_input_count());
        self.take_conditions_from_first_control(node);
    }

    pub unsafe fn take_conditions_from_first_control(&self, node: Ptr<Node>) {
        self.limits.set(node, Ptr::to(&mut self.limits.get(NodeProperties::get_control_input(node, 0))));
    }

    pub unsafe fn find_induction_variable(&self, node: Ptr<Node>) -> Ptr<InductionVariable> {
        let var = self.induction_vars.find_mut(Ptr::to(&mut (node.id() as i32)));
        if ne(var, self.induction_vars.end_mut()) {
            return var.arrow().second;
        }
        Ptr::null()
    }

    pub unsafe fn try_get_induction_variable(&self, phi: Ptr<Node>) -> Ptr<InductionVariable> {
        rt::dcheck!(2 == phi.op().value_input_count());
        let loop_ = NodeProperties::get_control_input(phi, 0);
        rt::dcheck!(matches!(loop_.opcode(), IrOpcodeValue::Loop));
        let initial = phi.input_at(0);
        let arith = phi.input_at(1);
        let mut arithmetic_type = ArithmeticType::Addition;
        if matches!(arith.opcode(), IrOpcodeValue::JSAdd)
            || matches!(arith.opcode(), IrOpcodeValue::NumberAdd)
            || matches!(arith.opcode(), IrOpcodeValue::SpeculativeNumberAdd)
            || matches!(arith.opcode(), IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd)
            || matches!(arith.opcode(), IrOpcodeValue::SpeculativeSmallIntegerAdd)
        {
            arithmetic_type = ArithmeticType::Addition;
        } else if matches!(arith.opcode(), IrOpcodeValue::JSSubtract)
            || matches!(arith.opcode(), IrOpcodeValue::NumberSubtract)
            || matches!(arith.opcode(), IrOpcodeValue::SpeculativeNumberSubtract)
            || matches!(arith.opcode(), IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract)
            || matches!(arith.opcode(), IrOpcodeValue::SpeculativeSmallIntegerSubtract)
        {
            arithmetic_type = ArithmeticType::Subtraction;
        } else {
            return Ptr::null();
        }
        // We allow a few additional conversions on the lhs of the arithmetic
        // operation. This needs to be kept in sync with the corresponding code in
        // {Typer::Visitor::induction_variable_phi_type_is_prefixed_point}.
        // TODO(jarin) Support both sides.
        let mut input = arith.input_at(0);
        if matches!(input.opcode(), IrOpcodeValue::SpeculativeToNumber)
            || matches!(input.opcode(), IrOpcodeValue::JSToNumber)
            || matches!(input.opcode(), IrOpcodeValue::JSToNumberConvertBigInt)
        {
            input = input.input_at(0);
        }
        if input != phi {
            return Ptr::null();
        }
        let mut effect_phi: Ptr<Node> = Ptr::null();
        let range = loop_.uses();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            if matches!(use_.opcode(), IrOpcodeValue::EffectPhi) {
                rt::dcheck!(effect_phi.is_null());
                effect_phi = use_;
            }
            begin.inc();
        }
        if effect_phi.is_null() {
            return Ptr::null();
        }
        let incr = arith.input_at(1);
        self.zone().make(InductionVariable::new(phi, effect_phi, arith, incr, initial, self.zone(), arithmetic_type))
    }

    pub unsafe fn detect_induction_variables(&self, loop_: Ptr<Node>) {
        if loop_.op().control_input_count() != 2 {
            return;
        }
        if FlagValues::TRACE_TURBO_LOOP.to_value() {
            printf(c"Loop variables for loop %i:".p(), rt::va!(loop_.id()));
        }
        let range = loop_.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let edge = begin.deref();
            if NodeProperties::is_control_edge(edge) && matches!(edge.from().opcode(), IrOpcodeValue::Phi) {
                let phi = edge.from();
                let induction_var = self.try_get_induction_variable(phi);
                if !induction_var.is_null() {
                    *self.induction_vars.index(Ptr::to(&mut (phi.id() as i32))).m() = induction_var;
                    if FlagValues::TRACE_TURBO_LOOP.to_value() {
                        printf(c" %i".p(), rt::va!(induction_var.phi().id()));
                    }
                }
            }
            begin.inc();
        }
        if FlagValues::TRACE_TURBO_LOOP.to_value() {
            printf(c"\n".p(), rt::va!());
        }
    }

    pub unsafe fn change_to_induction_variable_phis(&self) {
        let begin = self.induction_vars.begin_mut();
        let end = self.induction_vars.end_mut();
        while ne(begin, end) {
            'next: {
                let entry = *begin.deref();
                // It only make sense to analyze the induction variables if
                // there is a bound.
                let induction_var = entry.second;
                rt::dcheck!(matches!(phi_representation_of(induction_var.phi().op()), MachineRepresentation::Tagged));
                if induction_var.upper_bounds().empty() && induction_var.lower_bounds().empty() {
                    break 'next;
                }
                // Insert the increment value to the value inputs.
                induction_var.phi().insert_input(
                    self.graph().zone(),
                    induction_var.phi().input_count().wrapping_sub(1),
                    induction_var.increment(),
                );
                // Insert the bound inputs to the value inputs.
                let range = induction_var.lower_bounds();
                for bound in rt::values(range.begin(), range.end()) {
                    induction_var.phi().insert_input(
                        self.graph().zone(),
                        induction_var.phi().input_count().wrapping_sub(1),
                        bound.bound,
                    );
                }
                let range_2 = induction_var.upper_bounds();
                for bound in rt::values(range_2.begin(), range_2.end()) {
                    induction_var.phi().insert_input(
                        self.graph().zone(),
                        induction_var.phi().input_count().wrapping_sub(1),
                        bound.bound,
                    );
                }
                NodeProperties::change_op(
                    induction_var.phi(),
                    self.common().induction_variable_phi(induction_var.phi().input_count().wrapping_sub(1)),
                );
            }
            begin.inc();
        }
    }

    pub unsafe fn change_to_phis_and_insert_guards(&self) {
        let begin = self.induction_vars.begin_mut();
        let end = self.induction_vars.end_mut();
        while ne(begin, end) {
            let entry = *begin.deref();
            let induction_var = entry.second;
            if matches!(induction_var.phi().opcode(), IrOpcodeValue::InductionVariablePhi) {
                // Turn the induction variable phi back to normal phi.
                let value_count: i32 = 2;
                let control = NodeProperties::get_control_input(induction_var.phi(), 0);
                rt::dcheck!(value_count == control.op().control_input_count());
                induction_var.phi().trim_input_count(value_count + 1);
                induction_var.phi().replace_input(value_count, control);
                NodeProperties::change_op(
                    induction_var.phi(),
                    self.common().phi(MachineRepresentation::Tagged, value_count),
                );
                // If the backedge is not a subtype of the phi's type, we insert a sigma
                // to get the typing right.
                let backedge_value = induction_var.phi().input_at(1);
                let backedge_type = NodeProperties::get_type(backedge_value);
                let phi_type = NodeProperties::get_type(induction_var.phi());
                if !backedge_type.is(phi_type) {
                    let loop_ = NodeProperties::get_control_input(induction_var.phi(), 0);
                    let backedge_control = loop_.input_at(1);
                    let backedge_effect = NodeProperties::get_effect_input(induction_var.effect_phi(), 1);
                    let rename = self.graph().new_node_with_3_nodes(
                        self.common().type_guard(phi_type),
                        backedge_value,
                        backedge_effect,
                        backedge_control,
                    );
                    induction_var.effect_phi().replace_input(1, rename);
                    induction_var.phi().replace_input(1, rename);
                }
            }
            begin.inc();
        }
    }
}
