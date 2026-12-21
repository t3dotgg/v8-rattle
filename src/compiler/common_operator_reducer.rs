// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/common-operator-reducer.cc, src/compiler/common-operator-reducer.h

use std::ptr;
use crate::lib::utility::swap_mut;
use crate::src::base::logging::unreachable;
use crate::src::common::assert_scope::DisallowHeapAccessIf;
use crate::src::compiler::common_operator::{
    BranchSemantics, CommonOperatorBuilder, branch_hint_of, branch_parameters_of, deoptimize_parameters_of,
    if_value_parameters_of, negate_branch_hint, value_input_count_of_return,
};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Decision, Reducer, Reduction};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{
    Float32BinopMatcher, Float64BinopMatcher, HeapObjectMatcher, Int32BinopMatcher, Int32Matcher, ValueMatcher,
    skip_value_identities,
};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

/// Performs strength reduction on nodes that have common operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducer {
    pub base: AdvancedReducer,
    pub graph: Ptr<TFGraph>,
    pub broker: Ptr<JSHeapBroker>,
    pub common: Ptr<CommonOperatorBuilder>,
    pub machine: Ptr<MachineOperatorBuilder>,
    pub dead: Ptr<Node>,
    pub zone: Ptr<Zone>,
    pub default_branch_semantics: BranchSemantics,
}

rt::derives!(CommonOperatorReducer, base: AdvancedReducer);

impl CommonOperatorReducer {
    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"CommonOperatorReducer".p() }

    #[inline]
    pub unsafe fn branch_semantics_of(&self, branch: Ptr<Node>) -> BranchSemantics {
        let bs = branch_parameters_of(branch.op()).semantics();
        if !matches!(bs, BranchSemantics::Unspecified) {
            return bs;
        }
        self.default_branch_semantics
    }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.graph }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.common }

    #[inline]
    pub unsafe fn machine(&self) -> Ptr<MachineOperatorBuilder> { self.machine }

    #[inline]
    pub unsafe fn dead(&self) -> Ptr<Node> { self.dead }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducer),
    pub delete: unsafe fn(*mut CommonOperatorReducer),
    pub reducer_name: unsafe fn(*const CommonOperatorReducer) -> *const i8,
    pub finalize: unsafe fn(*mut CommonOperatorReducer),
    pub reduce: unsafe fn(*mut CommonOperatorReducer, *mut Node) -> Reduction,
}

pub static COMMON_OPERATOR_REDUCER_VTABLE: rt::Const<(rt::VTable<CommonOperatorReducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CommonOperatorReducerVtable {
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

impl CommonOperatorReducer {
    pub unsafe fn construct(
        &self,
        editor: Ptr<AdvancedReducerEditor>,
        graph: Ptr<TFGraph>,
        broker: Ptr<JSHeapBroker>,
        common: Ptr<CommonOperatorBuilder>,
        machine: Ptr<MachineOperatorBuilder>,
        temp_zone: Ptr<Zone>,
        default_branch_semantics: BranchSemantics,
    ) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_VTABLE));
        self.m().graph = graph;
        self.m().broker = broker;
        self.m().common = common;
        self.m().machine = machine;
        self.m().dead = graph.new_node_2(common.dead());
        self.m().zone = temp_zone;
        self.m().default_branch_semantics = default_branch_semantics;
        NodeProperties::set_type(self.dead, Type::none());
    }

    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        DisallowHeapAccessIf::new(self.broker().is_null());
        match node.opcode() {
            IrOpcodeValue::Branch => return self.reduce_branch(node),
            IrOpcodeValue::DeoptimizeIf | IrOpcodeValue::DeoptimizeUnless => {
                return self.reduce_deoptimize_conditional(node);
            }
            IrOpcodeValue::Merge => return self.reduce_merge(node),
            IrOpcodeValue::EffectPhi => return self.reduce_effect_phi(node),
            IrOpcodeValue::Phi => return self.reduce_phi(node),
            IrOpcodeValue::Return => return self.reduce_return(node),
            IrOpcodeValue::Select => return self.reduce_select(node),
            IrOpcodeValue::Switch => return self.reduce_switch(node),
            IrOpcodeValue::StaticAssert => return self.reduce_static_assert(node),
            IrOpcodeValue::TrapIf | IrOpcodeValue::TrapUnless => return self.reduce_trap_conditional(node),
            _ => {}
        }
        Reducer::no_change()
    }

    /// Helper to determine if conditions are true or false.
    pub unsafe fn decide_condition(&self, cond: Ptr<Node>, branch_semantics: BranchSemantics) -> Decision {
        let unwrapped = skip_value_identities(cond);
        match unwrapped.opcode() {
            IrOpcodeValue::Int32Constant => {
                rt::dcheck!(matches!(branch_semantics, BranchSemantics::Machine));
                let m = Int32Matcher::new(unwrapped);
                if *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&m) != 0 {
                    Decision::True
                } else {
                    Decision::False
                }
            }
            IrOpcodeValue::HeapConstant => {
                if matches!(branch_semantics, BranchSemantics::Machine) {
                    return Decision::True;
                }
                let m = HeapObjectMatcher::new(unwrapped);
                let maybe_result = m.ref_(self.broker).try_get_boolean_value(self.broker());
                if !maybe_result.has_value() {
                    return Decision::Unknown;
                }
                if *maybe_result.deref_mut() { Decision::True } else { Decision::False }
            }
            _ => Decision::Unknown,
        }
    }

    pub unsafe fn reduce_branch(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Branch));
        let branch_semantics = self.branch_semantics_of(node);
        let cond = node.input_at(0);
        // Swap IfTrue/IfFalse on {branch} if {cond} is a boolean_not and use the input
        // to boolean_not as new condition for {branch}. Note we assume that {cond} was
        // already properly optimized before we get here (as guaranteed by the graph
        // reduction logic). The same applies if {cond} is a Select acting as boolean
        // not (i.e. true being returned in the false case and vice versa).
        if matches!(cond.opcode(), IrOpcodeValue::BooleanNot)
            || (matches!(cond.opcode(), IrOpcodeValue::Select)
                && matches!(self.decide_condition(cond.input_at(1), branch_semantics), Decision::False)
                && matches!(self.decide_condition(cond.input_at(2), branch_semantics), Decision::True))
        {
            let range = node.uses();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let use_ = begin.deref();
                match use_.opcode() {
                    IrOpcodeValue::IfTrue => {
                        NodeProperties::change_op(use_, self.common().if_false());
                    }
                    IrOpcodeValue::IfFalse => {
                        NodeProperties::change_op(use_, self.common().if_true());
                    }
                    _ => {
                        unreachable!();
                    }
                }
                begin.inc();
            }
            // Update the condition of {branch}. No need to mark the uses for revisit,
            // since we tell the graph reducer that the {branch} was changed and the
            // graph reduction logic will ensure that the uses are revisited properly.
            node.replace_input(0, cond.input_at(0));
            // Negate the hint for {branch}.
            NodeProperties::change_op(
                node,
                self.common().branch(negate_branch_hint(branch_hint_of(node.op())), BranchSemantics::Unspecified),
            );
            return Reducer::changed(node);
        }
        let decision = self.decide_condition(cond, branch_semantics);
        if matches!(decision, Decision::Unknown) {
            return Reducer::no_change();
        }
        let control = node.input_at(1);
        let range = node.uses();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            match use_.opcode() {
                IrOpcodeValue::IfTrue => {
                    self.replace_with_replacement(
                        use_,
                        if matches!(decision, Decision::True) { control } else { self.dead() },
                    );
                }
                IrOpcodeValue::IfFalse => {
                    self.replace_with_replacement(
                        use_,
                        if matches!(decision, Decision::False) { control } else { self.dead() },
                    );
                }
                _ => {
                    unreachable!();
                }
            }
            begin.inc();
        }
        AdvancedReducer::replace(self.dead())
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
        // Swap DeoptimizeIf/DeoptimizeUnless on {node} if {cond} is a BooleaNot
        // and use the input to boolean_not as new condition for {node}.  Note we
        // assume that {cond} was already properly optimized before we get here
        // (as guaranteed by the graph reduction logic).
        if matches!(condition.opcode(), IrOpcodeValue::BooleanNot) {
            NodeProperties::replace_value_input(node, condition.input_at(0), 0);
            NodeProperties::change_op(
                node,
                if condition_is_true {
                    self.common().deoptimize_if(p.reason(), p.feedback())
                } else {
                    self.common().deoptimize_unless(p.reason(), p.feedback())
                },
            );
            return Reducer::changed(node);
        }
        let decision = self.decide_condition(condition, self.default_branch_semantics);
        if matches!(decision, Decision::Unknown) {
            return Reducer::no_change();
        }
        if condition_is_true == matches!(decision, Decision::True) {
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
        AdvancedReducer::replace(self.dead())
    }

    pub unsafe fn reduce_merge(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Merge));
        //
        // Check if this is a merge that belongs to an unused diamond, which means
        // that:
        //
        //  a) the {Merge} has no {Phi} or {effect_phi} uses, and
        //  b) the {Merge} has two inputs, one {if_true} and one {if_false}, which are
        //     both owned by the Merge, and
        //  c) and the {if_true} and {if_false} nodes point to the same {Branch}.
        //
        if node.input_count() == 2 {
            let range = node.uses();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let use_ = begin.deref();
                if IrOpcode::is_phi_opcode(use_.opcode()) {
                    return Reducer::no_change();
                }
                begin.inc();
            }
            let mut if_true = node.input_at(0);
            let mut if_false = node.input_at(1);
            if !matches!(if_true.opcode(), IrOpcodeValue::IfTrue) {
                swap_mut(if_true.p(), if_false.p());
            }
            if matches!(if_true.opcode(), IrOpcodeValue::IfTrue)
                && matches!(if_false.opcode(), IrOpcodeValue::IfFalse)
                && if_true.input_at(0) == if_false.input_at(0)
                && if_true.owned_by(node)
                && if_false.owned_by(node)
            {
                let branch = if_true.input_at(0);
                rt::dcheck!(matches!(branch.opcode(), IrOpcodeValue::Branch));
                rt::dcheck!(branch.owned_by_with_owner2(if_true, if_false));
                let control = branch.input_at(1);
                // Mark the {branch} as {Dead}.
                branch.trim_input_count(0);
                NodeProperties::change_op(branch, self.common().dead());
                return AdvancedReducer::replace(control);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_effect_phi(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::EffectPhi));
        let inputs = node.inputs();
        let effect_input_count = inputs.count().wrapping_sub(1);
        rt::dcheck!(1 <= effect_input_count);
        let merge = inputs.index(effect_input_count);
        rt::dcheck!(IrOpcode::is_merge_opcode(merge.opcode()));
        rt::dcheck!(effect_input_count == merge.input_count());
        let effect = inputs.index(0);
        rt::dcheck!(node != effect);
        for i in 1..effect_input_count {
            let input = inputs.index(i);
            if input == node {
                // Ignore redundant inputs.
                rt::dcheck!(matches!(merge.opcode(), IrOpcodeValue::Loop));
                continue;
            }
            if input != effect {
                return Reducer::no_change();
            }
        }
        // We might now be able to further reduce the {merge} node.
        self.revisit(merge);
        AdvancedReducer::replace(effect)
    }

    pub unsafe fn reduce_phi(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Phi));
        let inputs = node.inputs();
        let value_input_count = inputs.count().wrapping_sub(1);
        rt::dcheck!(1 <= value_input_count);
        let merge = inputs.index(value_input_count);
        rt::dcheck!(IrOpcode::is_merge_opcode(merge.opcode()));
        rt::dcheck!(value_input_count == merge.input_count());
        if value_input_count == 2 {
            // The following optimization tries to match `0 < v ? v : 0 - v`, which
            // corresponds in Turbofan to something like:
            //
            //       Branch(0 < v)
            //         /      \
            //        /        \
            //       v        0 - v
            //        \        /
            //         \      /
            //        phi(v, 0-v)
            //
            // And replace it by `fabs(v)`.
            // TODO(dmercadier): it seems that these optimizations never kick in. While
            // keeping them doesn't cost too much, we could consider removing them to
            // simplify the code and not maintain unused pieces of code.
            let mut vtrue = inputs.index(0);
            let mut vfalse = inputs.index(1);
            let merge_inputs = merge.inputs();
            let mut if_true = merge_inputs.index(0);
            let mut if_false = merge_inputs.index(1);
            if !matches!(if_true.opcode(), IrOpcodeValue::IfTrue) {
                swap_mut(if_true.p(), if_false.p());
                swap_mut(vtrue.p(), vfalse.p());
            }
            if matches!(if_true.opcode(), IrOpcodeValue::IfTrue)
                && matches!(if_false.opcode(), IrOpcodeValue::IfFalse)
                && if_true.input_at(0) == if_false.input_at(0)
            {
                let branch = if_true.input_at(0);
                // Check that the branch is not dead already.
                if !matches!(branch.opcode(), IrOpcodeValue::Branch) {
                    return Reducer::no_change();
                }
                let cond = branch.input_at(0);
                if matches!(cond.opcode(), IrOpcodeValue::Float32LessThan) {
                    rt::local!(mcond = Float32BinopMatcher::construct(cond));
                    if mcond.left().is(Ptr::to(&mut (0.0f64 as f32)))
                        && mcond.right().base.base.equals(vtrue)
                        && matches!(vfalse.opcode(), IrOpcodeValue::Float32Sub)
                    {
                        rt::local!(mvfalse = Float32BinopMatcher::construct(vfalse));
                        if mvfalse.left().is_zero() && mvfalse.right().base.base.equals(vtrue) {
                            // We might now be able to further reduce the {merge} node.
                            self.revisit(merge);
                            return self.change(node, self.machine().float32_abs(), vtrue);
                        }
                    }
                } else if matches!(cond.opcode(), IrOpcodeValue::Float64LessThan) {
                    rt::local!(mcond = Float64BinopMatcher::construct(cond));
                    if mcond.left().is(Ptr::to(&mut 0.0))
                        && mcond.right().equals(vtrue)
                        && matches!(vfalse.opcode(), IrOpcodeValue::Float64Sub)
                    {
                        rt::local!(mvfalse = Float64BinopMatcher::construct(vfalse));
                        if mvfalse.left().is_zero() && mvfalse.right().equals(vtrue) {
                            // We might now be able to further reduce the {merge} node.
                            self.revisit(merge);
                            return self.change(node, self.machine().float64_abs(), vtrue);
                        }
                    }
                } else if matches!(cond.opcode(), IrOpcodeValue::Int32LessThan) {
                    rt::local!(mcond = Int32BinopMatcher::construct(cond));
                    if mcond.left().is(Ptr::to(&mut 0))
                        && mcond.right().base.base.equals(vtrue)
                        && matches!(vfalse.opcode(), IrOpcodeValue::Int32Sub)
                    {
                        rt::local!(mvfalse = Int32BinopMatcher::construct(vfalse));
                        if mvfalse.left().is(Ptr::to(&mut 0)) && mvfalse.right().base.base.equals(vtrue) {
                            // We might now be able to further reduce the {merge} node.
                            self.revisit(merge);
                            if self.machine().word32_select().is_supported() {
                                // Select positive value with conditional move if is supported.
                                // If {vfalse}'s left input (0) is wrapped in a value identity
                                // (e.g. type_guard pinned inside {if_false}), we cannot reuse
                                // {vfalse} directly at {merge} as doing so would hoist it out of
                                // {if_false}. Create a fresh int32_sub using the unwrapped
                                // constant instead.
                                let mut false_value = vfalse;
                                if NodeProperties::is_value_identity(mvfalse.left().base.base.node(), Ptr::null()) {
                                    let zero = self.graph().new_node_2(self.common().int32_constant(0));
                                    false_value =
                                        self.graph().new_node_with_2_nodes(self.machine().int32_sub(), zero, vtrue);
                                }
                                let abs = self.graph().new_node_with_3_nodes(
                                    self.machine().word32_select().op(),
                                    cond,
                                    vtrue,
                                    false_value,
                                );
                                return AdvancedReducer::replace(abs);
                            } else {
                                // Generate absolute integer value.
                                //
                                //    let sign = input >> 31 in
                                //    (input ^ sign) - sign
                                let sign = self.graph().new_node_with_2_nodes(
                                    self.machine().word32_sar(),
                                    vtrue,
                                    self.graph().new_node_2(self.common().int32_constant(31)),
                                );
                                let abs = self.graph().new_node_with_2_nodes(
                                    self.machine().int32_sub(),
                                    self.graph().new_node_with_2_nodes(self.machine().word32_xor(), vtrue, sign),
                                    sign,
                                );
                                return AdvancedReducer::replace(abs);
                            }
                        }
                    }
                }
            }
        }
        let value = inputs.index(0);
        rt::dcheck!(node != value);
        for i in 1..value_input_count {
            let input = inputs.index(i);
            if input == node {
                // Ignore redundant inputs.
                rt::dcheck!(matches!(merge.opcode(), IrOpcodeValue::Loop));
                continue;
            }
            if input != value {
                return Reducer::no_change();
            }
        }
        // We might now be able to further reduce the {merge} node.
        self.revisit(merge);
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_return(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Return));
        let mut effect = NodeProperties::get_effect_input(node, 0);
        // TODO(mslekova): Port this to Turboshaft.
        if matches!(effect.opcode(), IrOpcodeValue::Checkpoint) {
            // Any {Return} node can never be used to insert a deoptimization point,
            // hence checkpoints can be cut out of the effect chain flowing into it.
            effect = NodeProperties::get_effect_input(effect, 0);
            NodeProperties::replace_effect_input(node, effect, 0);
            return Reducer::changed(node).followed_by(self.reduce_return(node));
        }
        // TODO(ahaas): Extend the reduction below to multiple return values.
        if value_input_count_of_return(node.op()) != 1 {
            return Reducer::no_change();
        }
        let pop_count = NodeProperties::get_value_input(node, 0);
        let value = NodeProperties::get_value_input(node, 1);
        let control = NodeProperties::get_control_input(node, 0);
        if matches!(value.opcode(), IrOpcodeValue::Phi)
            && NodeProperties::get_control_input(value, 0) == control
            && matches!(control.opcode(), IrOpcodeValue::Merge)
        {
            // This optimization pushes {Return} nodes through merges. It checks that
            // the return value is actually a {Phi} and the return control dependency
            // is the {Merge} to which the {Phi} belongs.

            // Value1 ... ValueN Control1 ... ControlN
            //   ^          ^       ^            ^
            //   |          |       |            |
            //   +----+-----+       +------+-----+
            //        |                    |
            //       Phi --------------> Merge
            //        ^                    ^
            //        |                    |
            //        |  +-----------------+
            //        |  |
            //       Return -----> Effect
            //         ^
            //         |
            //        End

            // Now the effect input to the {Return} node can be either an {effect_phi}
            // hanging off the same {Merge}, or the effect chain doesn't depend on the
            // {Phi} or the {Merge}, in which case we know that the effect input must
            // somehow dominate all merged branches.

            let control_inputs = control.inputs();
            let value_inputs = value.inputs();
            rt::dcheck!(0 != control_inputs.count());
            rt::dcheck!(control_inputs.count() == value_inputs.count().wrapping_sub(1));
            rt::dcheck!(matches!(self.graph().end().opcode(), IrOpcodeValue::End));
            rt::dcheck!(0 != self.graph().end().input_count());
            if control.owned_by_with_owner2(node, value) && value.owned_by(node) {
                for i in 0..control_inputs.count() {
                    // Create a new {Return} and connect it to {end}. We don't need to mark
                    // {end} as revisit, because we mark {node} as {Dead} below, which was
                    // previously connected to {end}, so we know for sure that at some point
                    // the reducer logic will visit {end} again.
                    let ret_ = self.graph().new_node_with_4_nodes(
                        node.op(),
                        pop_count,
                        value_inputs.index(i),
                        effect,
                        control_inputs.index(i),
                    );
                    self.merge_control_to_end(self.graph(), self.common(), ret_);
                }
                // Mark the Merge {control} and Return {node} as {dead}.
                self.replace_with_replacement(control, self.dead());
                return AdvancedReducer::replace(self.dead());
            } else if matches!(effect.opcode(), IrOpcodeValue::EffectPhi)
                && NodeProperties::get_control_input(effect, 0) == control
            {
                let effect_inputs = effect.inputs();
                rt::dcheck!(control_inputs.count() == effect_inputs.count().wrapping_sub(1));
                for i in 0..control_inputs.count() {
                    // Create a new {Return} and connect it to {end}. We don't need to mark
                    // {end} as revisit, because we mark {node} as {Dead} below, which was
                    // previously connected to {end}, so we know for sure that at some point
                    // the reducer logic will visit {end} again.
                    let ret_ = self.graph().new_node_with_4_nodes(
                        node.op(),
                        pop_count,
                        value_inputs.index(i),
                        effect_inputs.index(i),
                        control_inputs.index(i),
                    );
                    self.merge_control_to_end(self.graph(), self.common(), ret_);
                }
                // Mark the Merge {control} and Return {node} as {dead}.
                self.replace_with_replacement(control, self.dead());
                return AdvancedReducer::replace(self.dead());
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_select(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Select));
        let cond = node.input_at(0);
        let vtrue = node.input_at(1);
        let vfalse = node.input_at(2);
        if vtrue == vfalse {
            return AdvancedReducer::replace(vtrue);
        }
        match self.decide_condition(cond, self.default_branch_semantics) {
            Decision::True => return AdvancedReducer::replace(vtrue),
            Decision::False => return AdvancedReducer::replace(vfalse),
            Decision::Unknown => {}
        }
        // The following optimization tries to replace `select(0 < v ? v : 0 - v)` by
        // `fabs(v)`.
        // TODO(dmercadier): it seems that these optimizations never kick in. While
        // keeping them doesn't cost too much, we could consider removing them to
        // simplify the code and not maintain unused pieces of code.
        match cond.opcode() {
            IrOpcodeValue::Float32LessThan => {
                rt::local!(mcond = Float32BinopMatcher::construct(cond));
                if mcond.left().is(Ptr::to(&mut (0.0f64 as f32)))
                    && mcond.right().base.base.equals(vtrue)
                    && matches!(vfalse.opcode(), IrOpcodeValue::Float32Sub)
                {
                    rt::local!(mvfalse = Float32BinopMatcher::construct(vfalse));
                    if mvfalse.left().is_zero() && mvfalse.right().base.base.equals(vtrue) {
                        return self.change(node, self.machine().float32_abs(), vtrue);
                    }
                }
            }
            IrOpcodeValue::Float64LessThan => {
                rt::local!(mcond = Float64BinopMatcher::construct(cond));
                if mcond.left().is(Ptr::to(&mut 0.0))
                    && mcond.right().equals(vtrue)
                    && matches!(vfalse.opcode(), IrOpcodeValue::Float64Sub)
                {
                    rt::local!(mvfalse = Float64BinopMatcher::construct(vfalse));
                    if mvfalse.left().is_zero() && mvfalse.right().equals(vtrue) {
                        return self.change(node, self.machine().float64_abs(), vtrue);
                    }
                }
            }
            _ => {}
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_switch(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Switch));
        let switched_value = node.input_at(0);
        let control = node.input_at(1);
        // Attempt to constant match the switched value against the if_value cases. If
        // no case matches, then use the if_default. We don't bother marking
        // non-matching cases as dead code (same for an unused if_default), because the
        // Switch itself will be marked as dead code.
        let mswitched = Int32Matcher::new(switched_value);
        if mswitched.base.has_resolved_value_2() {
            let mut matched = false;
            let projection_count = node.op().control_output_count() as usize;
            let projections = self.zone.allocate_array::<Ptr<Node>>(projection_count);
            NodeProperties::collect_control_projections(node, projections, projection_count);
            for i in 0..projection_count.wrapping_sub(1) {
                let if_value = *projections.add(i);
                rt::dcheck!(matches!(if_value.opcode(), IrOpcodeValue::IfValue));
                let p = if_value_parameters_of(if_value.op());
                if p.value()
                    == *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&mswitched)
                {
                    matched = true;
                    self.replace_with_replacement(if_value, control);
                    break;
                }
            }
            if !matched {
                let if_default = *projections.add(projection_count.wrapping_sub(1));
                rt::dcheck!(matches!(if_default.opcode(), IrOpcodeValue::IfDefault));
                self.replace_with_replacement(if_default, control);
            }
            return AdvancedReducer::replace(self.dead());
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_static_assert(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::StaticAssert));
        let cond = node.input_at(0);
        let decision = self.decide_condition(cond, self.default_branch_semantics);
        if matches!(decision, Decision::True) {
            self.relax_effects_and_controls(node);
            Reducer::changed(node)
        } else {
            Reducer::no_change()
        }
    }

    pub unsafe fn reduce_trap_conditional(&self, trap: Ptr<Node>) -> Reduction {
        rt::dcheck!(
            matches!(trap.opcode(), IrOpcodeValue::TrapIf) || matches!(trap.opcode(), IrOpcodeValue::TrapUnless)
        );
        let trapping_condition = matches!(trap.opcode(), IrOpcodeValue::TrapIf);
        let cond = trap.input_at(0);
        let decision = self.decide_condition(cond, self.default_branch_semantics);
        if matches!(decision, Decision::Unknown) {
            Reducer::no_change()
        } else if matches!(decision, Decision::True) == trapping_condition {
            // This will always trap. Mark its outputs as dead and connect it to
            // graph()->end().
            self.replace_with_value(trap, self.dead(), self.dead(), self.dead());
            let control = self.graph().new_node_with_2_nodes(self.common().throw(), trap, trap);
            self.merge_control_to_end(self.graph(), self.common(), control);
            Reducer::changed(trap)
        } else {
            // This will not trap, remove it by relaxing effect/control.
            let control = NodeProperties::get_control_input(trap, 0);
            self.replace_with_value(trap, self.dead(), Ptr::null(), Ptr::null());
            trap.kill();
            // The argument below is irrelevant, picked {control} for debugging.
            AdvancedReducer::replace(control)
        }
    }

    pub unsafe fn change(&self, node: Ptr<Node>, op: Ptr<Operator>, a: Ptr<Node>) -> Reduction {
        node.replace_input(0, a);
        node.trim_input_count(1);
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }

    pub unsafe fn change_with_node(&self, node: Ptr<Node>, op: Ptr<Operator>, a: Ptr<Node>, b: Ptr<Node>) -> Reduction {
        node.replace_input(0, a);
        node.replace_input(1, b);
        node.trim_input_count(2);
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }
}
