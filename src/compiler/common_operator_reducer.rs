// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/common-operator-reducer.cc, src/compiler/common-operator-reducer.h

use crate::lib::optional::optional;
use crate::lib::utility::swap_ref;
use crate::src::base::logging::unreachable;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::common::assert_scope::DisallowHeapAccessIf;
use crate::src::compiler::common_operator::{
    BranchSemantics, CommonOperatorBuilder, DeoptimizeParameters, branch_hint_of, branch_parameters_of,
    deoptimize_parameters_of, if_value_parameters_of, negate_branch_hint, value_input_count_of_return,
};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Decision, Reducer, Reduction};
use crate::src::compiler::heap_refs::ObjectRef;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::{Node, UsesConstIterator};
use crate::src::compiler::node_matchers::{
    BinopMatcher, BinopMatcherFloat32Matcher, BinopMatcherInt32Matcher, BoxedFloatMatcher, FloatMatcher,
    HeapObjectMatcherImpl, IntMatcher, ValueMatcher, skip_value_identities,
};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::zone::zone::Zone;

/// Performs strength reduction on nodes that have common operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducer {
    pub base: AdvancedReducer,
    pub graph: *mut TFGraph,
    pub broker: *mut JSHeapBroker,
    pub common: *mut CommonOperatorBuilder,
    pub machine: *mut MachineOperatorBuilder,
    pub dead: *mut Node,
    pub zone: *mut Zone,
    pub default_branch_semantics: BranchSemantics,
}

impl CommonOperatorReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"CommonOperatorReducer".as_ptr() }

    #[inline]
    pub unsafe fn branch_semantics_of(this: *mut Self, branch: *const Node) -> BranchSemantics {
        let bs = (*branch_parameters_of(Node::op(branch))).semantics();
        if !matches!(bs, BranchSemantics::Unspecified) {
            return bs;
        }
        (*this).default_branch_semantics
    }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { (*this).graph }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker }

    #[inline]
    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder { (*this).common }

    #[inline]
    pub unsafe fn machine(this: *const Self) -> *mut MachineOperatorBuilder { (*this).machine }

    #[inline]
    pub unsafe fn dead(this: *const Self) -> *mut Node { (*this).dead }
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
        type_info: std::ptr::null(),
        slots: CommonOperatorReducerVtable {
            destroy: CommonOperatorReducer::destroy,
            delete: |p0| unsafe {
                CommonOperatorReducer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: CommonOperatorReducer::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: CommonOperatorReducer::reduce,
        },
    },));

impl CommonOperatorReducer {
    pub unsafe fn construct(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        graph: *mut TFGraph,
        broker: *mut JSHeapBroker,
        common: *mut CommonOperatorBuilder,
        machine: *mut MachineOperatorBuilder,
        temp_zone: *mut Zone,
        default_branch_semantics: BranchSemantics,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const COMMON_OPERATOR_REDUCER_VTABLE.0.0.slots as *const rt::Table;
        (*this).graph = graph;
        (*this).broker = broker;
        (*this).common = common;
        (*this).machine = machine;
        (*this).dead = TFGraph::new_node_2(graph, CommonOperatorBuilder::dead(common));
        (*this).zone = temp_zone;
        (*this).default_branch_semantics = default_branch_semantics;
        NodeProperties::set_type((*this).dead, Type::none());
    }

    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(no_heap_access = DisallowHeapAccessIf::construct(Self::broker(this).is_null()));
        match Node::opcode(node) {
            IrOpcodeValue::Branch => return Self::reduce_branch(this, node),
            IrOpcodeValue::DeoptimizeIf | IrOpcodeValue::DeoptimizeUnless => {
                return Self::reduce_deoptimize_conditional(this, node);
            }
            IrOpcodeValue::Merge => return Self::reduce_merge(this, node),
            IrOpcodeValue::EffectPhi => return Self::reduce_effect_phi(this, node),
            IrOpcodeValue::Phi => return Self::reduce_phi(this, node),
            IrOpcodeValue::Return => return Self::reduce_return(this, node),
            IrOpcodeValue::Select => return Self::reduce_select(this, node),
            IrOpcodeValue::Switch => return Self::reduce_switch(this, node),
            IrOpcodeValue::StaticAssert => return Self::reduce_static_assert(this, node),
            IrOpcodeValue::TrapIf | IrOpcodeValue::TrapUnless => return Self::reduce_trap_conditional(this, node),
            _ => {}
        }
        Reducer::no_change()
    }

    /// Helper to determine if conditions are true or false.
    pub unsafe fn decide_condition(this: *mut Self, cond: *mut Node, branch_semantics: BranchSemantics) -> Decision {
        let unwrapped = skip_value_identities(cond);
        match Node::opcode(unwrapped) {
            IrOpcodeValue::Int32Constant => {
                let m = IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::new(unwrapped);
                if *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&raw const m.base)
                    != 0
                {
                    Decision::True
                } else {
                    Decision::False
                }
            }
            IrOpcodeValue::HeapConstant => {
                if matches!(branch_semantics, BranchSemantics::Machine) {
                    return Decision::True;
                }
                let m = HeapObjectMatcherImpl::new(unwrapped);
                let mut maybe_result = ObjectRef::try_get_boolean_value(
                    &HeapObjectMatcherImpl::ref_(&raw const m, (*this).broker).base,
                    Self::broker(this),
                );
                if !maybe_result.base.base.base.base.base.has_value() {
                    return Decision::Unknown;
                }
                if *optional::<bool>::deref_mut(&raw mut maybe_result) { Decision::True } else { Decision::False }
            }
            _ => Decision::Unknown,
        }
    }

    pub unsafe fn reduce_branch(this: *mut Self, node: *mut Node) -> Reduction {
        let branch_semantics = Self::branch_semantics_of(this, node);
        let cond = Node::input_at(node, 0);
        // Swap IfTrue/IfFalse on {branch} if {cond} is a boolean_not and use the input
        // to boolean_not as new condition for {branch}. Note we assume that {cond} was
        // already properly optimized before we get here (as guaranteed by the graph
        // reduction logic). The same applies if {cond} is a Select acting as boolean
        // not (i.e. true being returned in the false case and vice versa).
        if matches!(Node::opcode(cond), IrOpcodeValue::BooleanNot)
            || (matches!(Node::opcode(cond), IrOpcodeValue::Select)
                && matches!(Self::decide_condition(this, Node::input_at(cond, 1), branch_semantics), Decision::False)
                && matches!(Self::decide_condition(this, Node::input_at(cond, 2), branch_semantics), Decision::True))
        {
            let range = Node::uses(node);
            let mut begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let use_ = begin.deref();
                match Node::opcode(use_) {
                    IrOpcodeValue::IfTrue => {
                        NodeProperties::change_op(use_, CommonOperatorBuilder::if_false(Self::common(this)));
                    }
                    IrOpcodeValue::IfFalse => {
                        NodeProperties::change_op(use_, CommonOperatorBuilder::if_true(Self::common(this)));
                    }
                    _ => {
                        unreachable!();
                    }
                }
                UsesConstIterator::inc(&raw mut begin);
            }
            // Update the condition of {branch}. No need to mark the uses for revisit,
            // since we tell the graph reducer that the {branch} was changed and the
            // graph reduction logic will ensure that the uses are revisited properly.
            Node::replace_input(node, 0, Node::input_at(cond, 0));
            // Negate the hint for {branch}.
            NodeProperties::change_op(
                node,
                CommonOperatorBuilder::branch(
                    Self::common(this),
                    negate_branch_hint(branch_hint_of(Node::op(node))),
                    BranchSemantics::Unspecified,
                ),
            );
            return Reducer::changed(node);
        }
        let decision = Self::decide_condition(this, cond, branch_semantics);
        if matches!(decision, Decision::Unknown) {
            return Reducer::no_change();
        }
        let control = Node::input_at(node, 1);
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
                        if matches!(decision, Decision::True) { control } else { Self::dead(this) },
                    );
                }
                IrOpcodeValue::IfFalse => {
                    AdvancedReducer::replace_with_replacement(
                        this as *mut AdvancedReducer,
                        use_,
                        if matches!(decision, Decision::False) { control } else { Self::dead(this) },
                    );
                }
                _ => {
                    unreachable!();
                }
            }
            UsesConstIterator::inc(&raw mut begin);
        }
        AdvancedReducer::replace(Self::dead(this))
    }

    pub unsafe fn reduce_deoptimize_conditional(this: *mut Self, node: *mut Node) -> Reduction {
        let condition_is_true = matches!(Node::opcode(node), IrOpcodeValue::DeoptimizeUnless);
        let p = *deoptimize_parameters_of(Node::op(node));
        let condition = NodeProperties::get_value_input(node, 0);
        let frame_state = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut control = NodeProperties::get_control_input(node, 0);
        // Swap DeoptimizeIf/DeoptimizeUnless on {node} if {cond} is a BooleaNot
        // and use the input to boolean_not as new condition for {node}.  Note we
        // assume that {cond} was already properly optimized before we get here
        // (as guaranteed by the graph reduction logic).
        if matches!(Node::opcode(condition), IrOpcodeValue::BooleanNot) {
            NodeProperties::replace_value_input(node, Node::input_at(condition, 0), 0);
            NodeProperties::change_op(
                node,
                if condition_is_true {
                    CommonOperatorBuilder::deoptimize_if(
                        Self::common(this),
                        DeoptimizeParameters::reason(&raw const p),
                        DeoptimizeParameters::feedback(&raw const p),
                    )
                } else {
                    CommonOperatorBuilder::deoptimize_unless(
                        Self::common(this),
                        DeoptimizeParameters::reason(&raw const p),
                        DeoptimizeParameters::feedback(&raw const p),
                    )
                },
            );
            return Reducer::changed(node);
        }
        let decision = Self::decide_condition(this, condition, (*this).default_branch_semantics);
        if matches!(decision, Decision::Unknown) {
            return Reducer::no_change();
        }
        if condition_is_true == matches!(decision, Decision::True) {
            AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, Self::dead(this), effect, control);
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
        AdvancedReducer::replace(Self::dead(this))
    }

    pub unsafe fn reduce_merge(this: *mut Self, node: *mut Node) -> Reduction {
        //
        // Check if this is a merge that belongs to an unused diamond, which means
        // that:
        //
        //  a) the {Merge} has no {Phi} or {effect_phi} uses, and
        //  b) the {Merge} has two inputs, one {if_true} and one {if_false}, which are
        //     both owned by the Merge, and
        //  c) and the {if_true} and {if_false} nodes point to the same {Branch}.
        //
        if Node::input_count(node) == 2 {
            let range = Node::uses(node);
            let mut begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let use_ = begin.deref();
                if IrOpcode::is_phi_opcode(Node::opcode(use_)) {
                    return Reducer::no_change();
                }
                UsesConstIterator::inc(&raw mut begin);
            }
            let mut if_true = Node::input_at(node, 0);
            let mut if_false = Node::input_at(node, 1);
            if !matches!(Node::opcode(if_true), IrOpcodeValue::IfTrue) {
                swap_ref::<*mut Node>(&raw mut if_true, &raw mut if_false);
            }
            if matches!(Node::opcode(if_true), IrOpcodeValue::IfTrue)
                && matches!(Node::opcode(if_false), IrOpcodeValue::IfFalse)
                && Node::input_at(if_true, 0) == Node::input_at(if_false, 0)
                && Node::owned_by(if_true, node)
                && Node::owned_by(if_false, node)
            {
                let branch = Node::input_at(if_true, 0);
                let control = Node::input_at(branch, 1);
                // Mark the {branch} as {Dead}.
                Node::trim_input_count(branch, 0);
                NodeProperties::change_op(branch, CommonOperatorBuilder::dead(Self::common(this)));
                return AdvancedReducer::replace(control);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_effect_phi(this: *mut Self, node: *mut Node) -> Reduction {
        let inputs = Node::inputs(node);
        let effect_input_count = inputs.count().wrapping_sub(1);
        let merge = inputs.index(effect_input_count);
        let effect = inputs.index(0);
        for i in 1..effect_input_count {
            let input = inputs.index(i);
            if input == node {
                // Ignore redundant inputs.
                continue;
            }
            if input != effect {
                return Reducer::no_change();
            }
        }
        // We might now be able to further reduce the {merge} node.
        AdvancedReducer::revisit(this as *mut AdvancedReducer, merge);
        AdvancedReducer::replace(effect)
    }

    pub unsafe fn reduce_phi(this: *mut Self, node: *mut Node) -> Reduction {
        let inputs = Node::inputs(node);
        let value_input_count = inputs.count().wrapping_sub(1);
        let merge = inputs.index(value_input_count);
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
            let merge_inputs = Node::inputs(merge);
            let mut if_true = merge_inputs.index(0);
            let mut if_false = merge_inputs.index(1);
            if !matches!(Node::opcode(if_true), IrOpcodeValue::IfTrue) {
                swap_ref::<*mut Node>(&raw mut if_true, &raw mut if_false);
                swap_ref::<*mut Node>(&raw mut vtrue, &raw mut vfalse);
            }
            if matches!(Node::opcode(if_true), IrOpcodeValue::IfTrue)
                && matches!(Node::opcode(if_false), IrOpcodeValue::IfFalse)
                && Node::input_at(if_true, 0) == Node::input_at(if_false, 0)
            {
                let branch = Node::input_at(if_true, 0);
                // Check that the branch is not dead already.
                if !matches!(Node::opcode(branch), IrOpcodeValue::Branch) {
                    return Reducer::no_change();
                }
                let cond = Node::input_at(branch, 0);
                if matches!(Node::opcode(cond), IrOpcodeValue::Float32LessThan) {
                    rt::local!(mcond = BinopMatcherFloat32Matcher::construct(cond));
                    if FloatMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::is(
                        BinopMatcherFloat32Matcher::left(mcond),
                        &(0.0f64 as f32),
                    ) && (*BinopMatcherFloat32Matcher::right(mcond)).base.base.equals(vtrue)
                        && matches!(Node::opcode(vfalse), IrOpcodeValue::Float32Sub)
                    {
                        rt::local!(mvfalse = BinopMatcherFloat32Matcher::construct(vfalse));
                        if FloatMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::is_zero(
                            BinopMatcherFloat32Matcher::left(mvfalse),
                        ) && (*BinopMatcherFloat32Matcher::right(mvfalse)).base.base.equals(vtrue)
                        {
                            // We might now be able to further reduce the {merge} node.
                            AdvancedReducer::revisit(this as *mut AdvancedReducer, merge);
                            return Self::change(
                                this,
                                node,
                                MachineOperatorBuilder::float32_abs(Self::machine(this)),
                                vtrue,
                            );
                        }
                    }
                } else if matches!(Node::opcode(cond), IrOpcodeValue::Float64LessThan) {
                    rt::local!(
                        mcond = BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::construct(
                            cond
                        )
                    );
                    if BoxedFloatMatcher::is(
                        BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(mcond),
                        &0.0,
                    ) && (*BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(mcond))
                        .base
                        .base
                        .equals(vtrue)
                        && matches!(Node::opcode(vfalse), IrOpcodeValue::Float64Sub)
                    {
                        rt::local!(
                            mvfalse =
                                BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::construct(
                                    vfalse
                                )
                        );
                        if BoxedFloatMatcher::is_zero(BinopMatcher::<
                            BoxedFloatMatcher,
                            { MachineRepresentation::Float64 as u8 },
                        >::left(mvfalse))
                            && (*BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(
                                mvfalse,
                            ))
                            .base
                            .base
                            .equals(vtrue)
                        {
                            // We might now be able to further reduce the {merge} node.
                            AdvancedReducer::revisit(this as *mut AdvancedReducer, merge);
                            return Self::change(
                                this,
                                node,
                                MachineOperatorBuilder::float64_abs(Self::machine(this)),
                                vtrue,
                            );
                        }
                    }
                } else if matches!(Node::opcode(cond), IrOpcodeValue::Int32LessThan) {
                    rt::local!(mcond = BinopMatcherInt32Matcher::construct(cond));
                    if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                        BinopMatcherInt32Matcher::left(mcond),
                        &0,
                    ) && (*BinopMatcherInt32Matcher::right(mcond)).base.base.equals(vtrue)
                        && matches!(Node::opcode(vfalse), IrOpcodeValue::Int32Sub)
                    {
                        rt::local!(mvfalse = BinopMatcherInt32Matcher::construct(vfalse));
                        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                            BinopMatcherInt32Matcher::left(mvfalse),
                            &0,
                        ) && (*BinopMatcherInt32Matcher::right(mvfalse)).base.base.equals(vtrue)
                        {
                            // We might now be able to further reduce the {merge} node.
                            AdvancedReducer::revisit(this as *mut AdvancedReducer, merge);
                            if MachineOperatorBuilder::word32_select(Self::machine(this)).is_supported() {
                                // Select positive value with conditional move if is supported.
                                // If {vfalse}'s left input (0) is wrapped in a value identity
                                // (e.g. type_guard pinned inside {if_false}), we cannot reuse
                                // {vfalse} directly at {merge} as doing so would hoist it out of
                                // {if_false}. Create a fresh int32_sub using the unwrapped
                                // constant instead.
                                let mut false_value = vfalse;
                                if NodeProperties::is_value_identity(
                                    (*BinopMatcherInt32Matcher::left(mvfalse)).base.base.node(),
                                    std::ptr::null_mut::<*mut Node>(),
                                ) {
                                    let zero = TFGraph::new_node_2(
                                        Self::graph(this),
                                        CommonOperatorBuilder::int32_constant(Self::common(this), 0),
                                    );
                                    false_value = TFGraph::new_node_node_operator_node(
                                        Self::graph(this),
                                        MachineOperatorBuilder::int32_sub(Self::machine(this)),
                                        zero,
                                        vtrue,
                                    );
                                }
                                let abs = TFGraph::new_node_node_node_operator_3(
                                    Self::graph(this),
                                    MachineOperatorBuilder::word32_select(Self::machine(this)).op(),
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
                                let sign = TFGraph::new_node_node_operator_node(
                                    Self::graph(this),
                                    MachineOperatorBuilder::word32_sar(Self::machine(this)),
                                    vtrue,
                                    TFGraph::new_node_2(
                                        Self::graph(this),
                                        CommonOperatorBuilder::int32_constant(Self::common(this), 31),
                                    ),
                                );
                                let abs = TFGraph::new_node_node_operator_node(
                                    Self::graph(this),
                                    MachineOperatorBuilder::int32_sub(Self::machine(this)),
                                    TFGraph::new_node_node_operator_node(
                                        Self::graph(this),
                                        MachineOperatorBuilder::word32_xor(Self::machine(this)),
                                        vtrue,
                                        sign,
                                    ),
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
        for i in 1..value_input_count {
            let input = inputs.index(i);
            if input == node {
                // Ignore redundant inputs.
                continue;
            }
            if input != value {
                return Reducer::no_change();
            }
        }
        // We might now be able to further reduce the {merge} node.
        AdvancedReducer::revisit(this as *mut AdvancedReducer, merge);
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_return(this: *mut Self, node: *mut Node) -> Reduction {
        let mut effect = NodeProperties::get_effect_input(node, 0);
        // TODO(mslekova): Port this to Turboshaft.
        if matches!(Node::opcode(effect), IrOpcodeValue::Checkpoint) {
            // Any {Return} node can never be used to insert a deoptimization point,
            // hence checkpoints can be cut out of the effect chain flowing into it.
            effect = NodeProperties::get_effect_input(effect, 0);
            NodeProperties::replace_effect_input(node, effect, 0);
            return Reducer::changed(node).followed_by(Self::reduce_return(this, node));
        }
        // TODO(ahaas): Extend the reduction below to multiple return values.
        if value_input_count_of_return(Node::op(node)) != 1 {
            return Reducer::no_change();
        }
        let pop_count = NodeProperties::get_value_input(node, 0);
        let value = NodeProperties::get_value_input(node, 1);
        let control = NodeProperties::get_control_input(node, 0);
        if matches!(Node::opcode(value), IrOpcodeValue::Phi)
            && NodeProperties::get_control_input(value, 0) == control
            && matches!(Node::opcode(control), IrOpcodeValue::Merge)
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

            let control_inputs = Node::inputs(control);
            let value_inputs = Node::inputs(value);
            if Node::owned_by_with_owner2(control, node, value) && Node::owned_by(value, node) {
                for i in 0..control_inputs.count() {
                    // Create a new {Return} and connect it to {end}. We don't need to mark
                    // {end} as revisit, because we mark {node} as {Dead} below, which was
                    // previously connected to {end}, so we know for sure that at some point
                    // the reducer logic will visit {end} again.
                    let ret_ = TFGraph::new_node_node_node_node_16(
                        Self::graph(this),
                        Node::op(node),
                        pop_count,
                        value_inputs.index(i),
                        effect,
                        control_inputs.index(i),
                    );
                    AdvancedReducer::merge_control_to_end(
                        this as *mut AdvancedReducer,
                        Self::graph(this),
                        Self::common(this),
                        ret_,
                    );
                }
                // Mark the Merge {control} and Return {node} as {dead}.
                AdvancedReducer::replace_with_replacement(this as *mut AdvancedReducer, control, Self::dead(this));
                return AdvancedReducer::replace(Self::dead(this));
            } else if matches!(Node::opcode(effect), IrOpcodeValue::EffectPhi)
                && NodeProperties::get_control_input(effect, 0) == control
            {
                let effect_inputs = Node::inputs(effect);
                for i in 0..control_inputs.count() {
                    // Create a new {Return} and connect it to {end}. We don't need to mark
                    // {end} as revisit, because we mark {node} as {Dead} below, which was
                    // previously connected to {end}, so we know for sure that at some point
                    // the reducer logic will visit {end} again.
                    let ret_ = TFGraph::new_node_node_node_node_16(
                        Self::graph(this),
                        Node::op(node),
                        pop_count,
                        value_inputs.index(i),
                        effect_inputs.index(i),
                        control_inputs.index(i),
                    );
                    AdvancedReducer::merge_control_to_end(
                        this as *mut AdvancedReducer,
                        Self::graph(this),
                        Self::common(this),
                        ret_,
                    );
                }
                // Mark the Merge {control} and Return {node} as {dead}.
                AdvancedReducer::replace_with_replacement(this as *mut AdvancedReducer, control, Self::dead(this));
                return AdvancedReducer::replace(Self::dead(this));
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_select(this: *mut Self, node: *mut Node) -> Reduction {
        let cond = Node::input_at(node, 0);
        let vtrue = Node::input_at(node, 1);
        let vfalse = Node::input_at(node, 2);
        if vtrue == vfalse {
            return AdvancedReducer::replace(vtrue);
        }
        match Self::decide_condition(this, cond, (*this).default_branch_semantics) {
            Decision::True => return AdvancedReducer::replace(vtrue),
            Decision::False => return AdvancedReducer::replace(vfalse),
            Decision::Unknown => {}
        }
        // The following optimization tries to replace `select(0 < v ? v : 0 - v)` by
        // `fabs(v)`.
        // TODO(dmercadier): it seems that these optimizations never kick in. While
        // keeping them doesn't cost too much, we could consider removing them to
        // simplify the code and not maintain unused pieces of code.
        match Node::opcode(cond) {
            IrOpcodeValue::Float32LessThan => {
                rt::local!(mcond = BinopMatcherFloat32Matcher::construct(cond));
                if FloatMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::is(
                    BinopMatcherFloat32Matcher::left(mcond),
                    &(0.0f64 as f32),
                ) && (*BinopMatcherFloat32Matcher::right(mcond)).base.base.equals(vtrue)
                    && matches!(Node::opcode(vfalse), IrOpcodeValue::Float32Sub)
                {
                    rt::local!(mvfalse = BinopMatcherFloat32Matcher::construct(vfalse));
                    if FloatMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::is_zero(
                        BinopMatcherFloat32Matcher::left(mvfalse),
                    ) && (*BinopMatcherFloat32Matcher::right(mvfalse)).base.base.equals(vtrue)
                    {
                        return Self::change(
                            this,
                            node,
                            MachineOperatorBuilder::float32_abs(Self::machine(this)),
                            vtrue,
                        );
                    }
                }
            }
            IrOpcodeValue::Float64LessThan => {
                rt::local!(
                    mcond =
                        BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::construct(cond)
                );
                if BoxedFloatMatcher::is(
                    BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(mcond),
                    &0.0,
                ) && (*BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(mcond))
                    .base
                    .base
                    .equals(vtrue)
                    && matches!(Node::opcode(vfalse), IrOpcodeValue::Float64Sub)
                {
                    rt::local!(
                        mvfalse =
                            BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::construct(
                                vfalse
                            )
                    );
                    if BoxedFloatMatcher::is_zero(BinopMatcher::<
                        BoxedFloatMatcher,
                        { MachineRepresentation::Float64 as u8 },
                    >::left(mvfalse))
                        && (*BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(
                            mvfalse,
                        ))
                        .base
                        .base
                        .equals(vtrue)
                    {
                        return Self::change(
                            this,
                            node,
                            MachineOperatorBuilder::float64_abs(Self::machine(this)),
                            vtrue,
                        );
                    }
                }
            }
            _ => {}
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_switch(this: *mut Self, node: *mut Node) -> Reduction {
        let switched_value = Node::input_at(node, 0);
        let control = Node::input_at(node, 1);
        // Attempt to constant match the switched value against the if_value cases. If
        // no case matches, then use the if_default. We don't bother marking
        // non-matching cases as dead code (same for an unused if_default), because the
        // Switch itself will be marked as dead code.
        let mswitched = IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::new(switched_value);
        if mswitched.base.has_resolved_value_2() {
            let mut matched = false;
            let projection_count = Operator::control_output_count(Node::op(node)) as usize;
            let projections = Zone::allocate_array::<*mut Node>((*this).zone, projection_count);
            NodeProperties::collect_control_projections(node, projections, projection_count);
            for i in 0..projection_count.wrapping_sub(1) {
                let if_value = *projections.add(i);
                let p = if_value_parameters_of(Node::op(if_value));
                if (*p).value()
                    == *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        &raw const mswitched.base,
                    )
                {
                    matched = true;
                    AdvancedReducer::replace_with_replacement(this as *mut AdvancedReducer, if_value, control);
                    break;
                }
            }
            if !matched {
                let if_default = *projections.add(projection_count.wrapping_sub(1));
                AdvancedReducer::replace_with_replacement(this as *mut AdvancedReducer, if_default, control);
            }
            return AdvancedReducer::replace(Self::dead(this));
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_static_assert(this: *mut Self, node: *mut Node) -> Reduction {
        let cond = Node::input_at(node, 0);
        let decision = Self::decide_condition(this, cond, (*this).default_branch_semantics);
        if matches!(decision, Decision::True) {
            AdvancedReducer::relax_effects_and_controls(this as *mut AdvancedReducer, node);
            Reducer::changed(node)
        } else {
            Reducer::no_change()
        }
    }

    pub unsafe fn reduce_trap_conditional(this: *mut Self, trap: *mut Node) -> Reduction {
        let trapping_condition = matches!(Node::opcode(trap), IrOpcodeValue::TrapIf);
        let cond = Node::input_at(trap, 0);
        let decision = Self::decide_condition(this, cond, (*this).default_branch_semantics);
        if matches!(decision, Decision::Unknown) {
            Reducer::no_change()
        } else if matches!(decision, Decision::True) == trapping_condition {
            // This will always trap. Mark its outputs as dead and connect it to
            // graph()->end().
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                trap,
                Self::dead(this),
                Self::dead(this),
                Self::dead(this),
            );
            let control = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::throw(Self::common(this)),
                trap,
                trap,
            );
            AdvancedReducer::merge_control_to_end(
                this as *mut AdvancedReducer,
                Self::graph(this),
                Self::common(this),
                control,
            );
            Reducer::changed(trap)
        } else {
            // This will not trap, remove it by relaxing effect/control.
            let control = NodeProperties::get_control_input(trap, 0);
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                trap,
                Self::dead(this),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            Node::kill(trap);
            // The argument below is irrelevant, picked {control} for debugging.
            AdvancedReducer::replace(control)
        }
    }

    pub unsafe fn change(this: *mut Self, node: *mut Node, op: *const Operator, a: *mut Node) -> Reduction {
        Node::replace_input(node, 0, a);
        Node::trim_input_count(node, 1);
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }

    pub unsafe fn change_with_b(
        this: *mut Self,
        node: *mut Node,
        op: *const Operator,
        a: *mut Node,
        b: *mut Node,
    ) -> Reduction {
        Node::replace_input(node, 0, a);
        Node::replace_input(node, 1, b);
        Node::trim_input_count(node, 2);
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }
}
