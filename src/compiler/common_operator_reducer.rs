// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/common-operator-reducer.cc, src/compiler/common-operator-reducer.h

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::assert_scope::DisallowHeapAccessIf;
use crate::src::compiler::common_operator::{
    BranchHintOf, BranchParametersOf, BranchSemantics, CommonOperatorBuilder, DeoptimizeParameters,
    DeoptimizeParametersOf, IfValueParametersOf, NegateBranchHint, ValueInputCountOfReturn, branch_semantics,
};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Decision, Reducer, Reduction, decision};
use crate::src::compiler::heap_refs::ObjectRef;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::{Node, Node_Uses_const_iterator};
use crate::src::compiler::node_matchers::{
    BinopMatcher, Float32BinopMatcher, Float64Matcher, FloatMatcher, HeapObjectMatcher, Int32BinopMatcher, IntMatcher,
    SkipValueIdentities, ValueMatcher,
};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::zone::zone::Zone;

impl CommonOperatorReducer {
    pub unsafe fn ctor(
        this: *mut Self,
        editor: *mut AdvancedReducer_Editor,
        graph: *mut TFGraph,
        broker: *mut JSHeapBroker,
        common: *mut CommonOperatorBuilder,
        machine: *mut MachineOperatorBuilder,
        temp_zone: *mut Zone,
        default_branch_semantics: BranchSemantics,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const CommonOperatorReducer_VTABLE.0.0.slots as *const rt::Table;
        (*this).graph_ = graph;
        (*this).broker_ = broker;
        (*this).common_ = common;
        (*this).machine_ = machine;
        (*this).dead_ = TFGraph::NewNode(graph, CommonOperatorBuilder::Dead(common));
        (*this).zone_ = temp_zone;
        (*this).default_branch_semantics_ = default_branch_semantics;
        NodeProperties::SetType((*this).dead_, Type::None_());
    }

    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(no_heap_access, DisallowHeapAccessIf);
        DisallowHeapAccessIf::ctor(no_heap_access, Self::broker(this).is_null());
        match Node::opcode(node) {
            IrOpcode::kBranch => return Self::ReduceBranch(this, node),
            IrOpcode::kDeoptimizeIf | IrOpcode::kDeoptimizeUnless => {
                return Self::ReduceDeoptimizeConditional(this, node);
            }
            IrOpcode::kMerge => return Self::ReduceMerge(this, node),
            IrOpcode::kEffectPhi => return Self::ReduceEffectPhi(this, node),
            IrOpcode::kPhi => return Self::ReducePhi(this, node),
            IrOpcode::kReturn => return Self::ReduceReturn(this, node),
            IrOpcode::kSelect => return Self::ReduceSelect(this, node),
            IrOpcode::kSwitch => return Self::ReduceSwitch(this, node),
            IrOpcode::kStaticAssert => return Self::ReduceStaticAssert(this, node),
            IrOpcode::kTrapIf | IrOpcode::kTrapUnless => return Self::ReduceTrapConditional(this, node),
            _ => {}
        }
        Reducer::NoChange()
    }

    /// Helper to determine if conditions are true or false.
    pub unsafe fn DecideCondition(this: *mut Self, cond: *mut Node, branch_semantics: BranchSemantics) -> Decision {
        let unwrapped = SkipValueIdentities(cond);
        match Node::opcode(unwrapped) {
            IrOpcode::kInt32Constant => {
                let m = IntMatcher::<i32, 27>::compiler_new_Node_ptr_ebc54(unwrapped);
                if *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(&raw const m.base) != 0 {
                    decision::kTrue
                } else {
                    decision::kFalse
                }
            }
            IrOpcode::kHeapConstant => {
                if branch_semantics == branch_semantics::kMachine {
                    return decision::kTrue;
                }
                let m = HeapObjectMatcher::new(unwrapped);
                let mut maybe_result = ObjectRef::TryGetBooleanValue(
                    &HeapObjectMatcher::Ref(&raw const m, (*this).broker_).base,
                    Self::broker(this),
                );
                if !maybe_result.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    return decision::kUnknown;
                }
                if *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut maybe_result) {
                    decision::kTrue
                } else {
                    decision::kFalse
                }
            }
            _ => decision::kUnknown,
        }
    }

    pub unsafe fn ReduceBranch(this: *mut Self, node: *mut Node) -> Reduction {
        let branch_semantics = Self::BranchSemanticsOf(this, node);
        let cond = Node::InputAt(node, 0);
        // Swap IfTrue/IfFalse on {branch} if {cond} is a BooleanNot and use the input
        // to BooleanNot as new condition for {branch}. Note we assume that {cond} was
        // already properly optimized before we get here (as guaranteed by the graph
        // reduction logic). The same applies if {cond} is a Select acting as boolean
        // not (i.e. true being returned in the false case and vice versa).
        if Node::opcode(cond) == IrOpcode::kBooleanNot
            || (Node::opcode(cond) == IrOpcode::kSelect
                && Self::DecideCondition(this, Node::InputAt(cond, 1), branch_semantics) == decision::kFalse
                && Self::DecideCondition(this, Node::InputAt(cond, 2), branch_semantics) == decision::kTrue)
        {
            let range_1 = Node::uses(node);
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.end();
            while begin_1.op_ne(end_1) {
                let use_ = begin_1.op_deref();
                match Node::opcode(use_) {
                    IrOpcode::kIfTrue => {
                        NodeProperties::ChangeOp(use_, CommonOperatorBuilder::IfFalse(Self::common(this)));
                    }
                    IrOpcode::kIfFalse => {
                        NodeProperties::ChangeOp(use_, CommonOperatorBuilder::IfTrue(Self::common(this)));
                    }
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
                Node_Uses_const_iterator::op_inc(&raw mut begin_1);
            }
            // Update the condition of {branch}. No need to mark the uses for revisit,
            // since we tell the graph reducer that the {branch} was changed and the
            // graph reduction logic will ensure that the uses are revisited properly.
            Node::ReplaceInput(node, 0, Node::InputAt(cond, 0));
            // Negate the hint for {branch}.
            NodeProperties::ChangeOp(
                node,
                CommonOperatorBuilder::Branch(
                    Self::common(this),
                    NegateBranchHint(BranchHintOf(Node::op(node))),
                    branch_semantics::kUnspecified,
                ),
            );
            return Reducer::Changed(node);
        }
        let decision = Self::DecideCondition(this, cond, branch_semantics);
        if decision == decision::kUnknown {
            return Reducer::NoChange();
        }
        let control = Node::InputAt(node, 1);
        let range_2 = Node::uses(node);
        let mut begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.op_ne(end_2) {
            let use_ = begin_2.op_deref();
            match Node::opcode(use_) {
                IrOpcode::kIfTrue => {
                    AdvancedReducer::Replace_Node_ptr_Node_ptr(
                        this as *mut AdvancedReducer,
                        use_,
                        if decision == decision::kTrue { control } else { Self::dead(this) },
                    );
                }
                IrOpcode::kIfFalse => {
                    AdvancedReducer::Replace_Node_ptr_Node_ptr(
                        this as *mut AdvancedReducer,
                        use_,
                        if decision == decision::kFalse { control } else { Self::dead(this) },
                    );
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            Node_Uses_const_iterator::op_inc(&raw mut begin_2);
        }
        AdvancedReducer::Replace(Self::dead(this))
    }

    pub unsafe fn ReduceDeoptimizeConditional(this: *mut Self, node: *mut Node) -> Reduction {
        let condition_is_true = Node::opcode(node) == IrOpcode::kDeoptimizeUnless;
        let p = *DeoptimizeParametersOf(Node::op(node));
        let condition = NodeProperties::GetValueInput(node, 0);
        let frame_state = NodeProperties::GetValueInput(node, 1);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let mut control = NodeProperties::GetControlInput(node, 0);
        // Swap DeoptimizeIf/DeoptimizeUnless on {node} if {cond} is a BooleaNot
        // and use the input to BooleanNot as new condition for {node}.  Note we
        // assume that {cond} was already properly optimized before we get here
        // (as guaranteed by the graph reduction logic).
        if Node::opcode(condition) == IrOpcode::kBooleanNot {
            NodeProperties::ReplaceValueInput(node, Node::InputAt(condition, 0), 0);
            NodeProperties::ChangeOp(
                node,
                if condition_is_true {
                    CommonOperatorBuilder::DeoptimizeIf(
                        Self::common(this),
                        DeoptimizeParameters::reason(&raw const p),
                        DeoptimizeParameters::feedback(&raw const p),
                    )
                } else {
                    CommonOperatorBuilder::DeoptimizeUnless(
                        Self::common(this),
                        DeoptimizeParameters::reason(&raw const p),
                        DeoptimizeParameters::feedback(&raw const p),
                    )
                },
            );
            return Reducer::Changed(node);
        }
        let decision = Self::DecideCondition(this, condition, (*this).default_branch_semantics_);
        if decision == decision::kUnknown {
            return Reducer::NoChange();
        }
        if condition_is_true == (decision == decision::kTrue) {
            AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, Self::dead(this), effect, control);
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
        AdvancedReducer::Replace(Self::dead(this))
    }

    pub unsafe fn ReduceMerge(this: *mut Self, node: *mut Node) -> Reduction {
        //
        // Check if this is a merge that belongs to an unused diamond, which means
        // that:
        //
        //  a) the {Merge} has no {Phi} or {EffectPhi} uses, and
        //  b) the {Merge} has two inputs, one {IfTrue} and one {IfFalse}, which are
        //     both owned by the Merge, and
        //  c) and the {IfTrue} and {IfFalse} nodes point to the same {Branch}.
        //
        if Node::InputCount(node) == 2 {
            let range_1 = Node::uses(node);
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.end();
            while begin_1.op_ne(end_1) {
                let use_ = begin_1.op_deref();
                if IrOpcode::IsPhiOpcode(Node::opcode(use_)) {
                    return Reducer::NoChange();
                }
                Node_Uses_const_iterator::op_inc(&raw mut begin_1);
            }
            let mut if_true = Node::InputAt(node, 0);
            let mut if_false = Node::InputAt(node, 1);
            if Node::opcode(if_true) != IrOpcode::kIfTrue {
                __Cr_swap_T_T_41_4e003::<*mut Node>(&raw mut if_true, &raw mut if_false);
            }
            if Node::opcode(if_true) == IrOpcode::kIfTrue
                && Node::opcode(if_false) == IrOpcode::kIfFalse
                && Node::InputAt(if_true, 0) == Node::InputAt(if_false, 0)
                && Node::OwnedBy(if_true, node)
                && Node::OwnedBy(if_false, node)
            {
                let branch = Node::InputAt(if_true, 0);
                let control = Node::InputAt(branch, 1);
                // Mark the {branch} as {Dead}.
                Node::TrimInputCount(branch, 0);
                NodeProperties::ChangeOp(branch, CommonOperatorBuilder::Dead(Self::common(this)));
                return AdvancedReducer::Replace(control);
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceEffectPhi(this: *mut Self, node: *mut Node) -> Reduction {
        let inputs = Node::inputs(node);
        let effect_input_count = inputs.count().wrapping_sub(1);
        let merge = inputs.op_index(effect_input_count);
        let effect = inputs.op_index(0);
        for i in 1..effect_input_count {
            let input = inputs.op_index(i);
            if input == node {
                // Ignore redundant inputs.
                continue;
            }
            if input != effect {
                return Reducer::NoChange();
            }
        }
        // We might now be able to further reduce the {merge} node.
        AdvancedReducer::Revisit(this as *mut AdvancedReducer, merge);
        AdvancedReducer::Replace(effect)
    }

    pub unsafe fn ReducePhi(this: *mut Self, node: *mut Node) -> Reduction {
        let inputs = Node::inputs(node);
        let value_input_count = inputs.count().wrapping_sub(1);
        let merge = inputs.op_index(value_input_count);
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
            let mut vtrue = inputs.op_index(0);
            let mut vfalse = inputs.op_index(1);
            let merge_inputs = Node::inputs(merge);
            let mut if_true = merge_inputs.op_index(0);
            let mut if_false = merge_inputs.op_index(1);
            if Node::opcode(if_true) != IrOpcode::kIfTrue {
                __Cr_swap_T_T_41_4e003::<*mut Node>(&raw mut if_true, &raw mut if_false);
                __Cr_swap_T_T_41_4e003::<*mut Node>(&raw mut vtrue, &raw mut vfalse);
            }
            if Node::opcode(if_true) == IrOpcode::kIfTrue
                && Node::opcode(if_false) == IrOpcode::kIfFalse
                && Node::InputAt(if_true, 0) == Node::InputAt(if_false, 0)
            {
                let branch = Node::InputAt(if_true, 0);
                // Check that the branch is not dead already.
                if Node::opcode(branch) != IrOpcode::kBranch {
                    return Reducer::NoChange();
                }
                let cond = Node::InputAt(branch, 0);
                if Node::opcode(cond) == IrOpcode::kFloat32LessThan {
                    rt::local!(mcond, Float32BinopMatcher);
                    Float32BinopMatcher::compiler_ctor_Node_ptr_b6581(mcond, cond);
                    if FloatMatcher::<f32, 30>::Is(Float32BinopMatcher::left(mcond), &(0.0f64 as f32))
                        && (*Float32BinopMatcher::right(mcond)).base.base.Equals(vtrue)
                        && Node::opcode(vfalse) == IrOpcode::kFloat32Sub
                    {
                        rt::local!(mvfalse, Float32BinopMatcher);
                        Float32BinopMatcher::compiler_ctor_Node_ptr_b6581(mvfalse, vfalse);
                        if FloatMatcher::<f32, 30>::IsZero(Float32BinopMatcher::left(mvfalse))
                            && (*Float32BinopMatcher::right(mvfalse)).base.base.Equals(vtrue)
                        {
                            // We might now be able to further reduce the {merge} node.
                            AdvancedReducer::Revisit(this as *mut AdvancedReducer, merge);
                            return Self::Change(
                                this,
                                node,
                                MachineOperatorBuilder::Float32Abs(Self::machine(this)),
                                vtrue,
                            );
                        }
                    }
                } else if Node::opcode(cond) == IrOpcode::kFloat64LessThan {
                    rt::local!(mcond, BinopMatcher<Float64Matcher, 18>);
                    BinopMatcher::<Float64Matcher, 18>::compiler_ctor_Node_ptr_074c4(mcond, cond);
                    if Float64Matcher::Is(BinopMatcher::<Float64Matcher, 18>::left(mcond), &0.0)
                        && (*BinopMatcher::<Float64Matcher, 18>::right(mcond)).base.base.Equals(vtrue)
                        && Node::opcode(vfalse) == IrOpcode::kFloat64Sub
                    {
                        rt::local!(mvfalse, BinopMatcher<Float64Matcher, 18>);
                        BinopMatcher::<Float64Matcher, 18>::compiler_ctor_Node_ptr_074c4(mvfalse, vfalse);
                        if Float64Matcher::IsZero(BinopMatcher::<Float64Matcher, 18>::left(mvfalse))
                            && (*BinopMatcher::<Float64Matcher, 18>::right(mvfalse)).base.base.Equals(vtrue)
                        {
                            // We might now be able to further reduce the {merge} node.
                            AdvancedReducer::Revisit(this as *mut AdvancedReducer, merge);
                            return Self::Change(
                                this,
                                node,
                                MachineOperatorBuilder::Float64Abs(Self::machine(this)),
                                vtrue,
                            );
                        }
                    }
                } else if Node::opcode(cond) == IrOpcode::kInt32LessThan {
                    rt::local!(mcond, Int32BinopMatcher);
                    Int32BinopMatcher::compiler_ctor_Node_ptr_49410(mcond, cond);
                    if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::left(mcond), &0)
                        && (*Int32BinopMatcher::right(mcond)).base.base.Equals(vtrue)
                        && Node::opcode(vfalse) == IrOpcode::kInt32Sub
                    {
                        rt::local!(mvfalse, Int32BinopMatcher);
                        Int32BinopMatcher::compiler_ctor_Node_ptr_49410(mvfalse, vfalse);
                        if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::left(mvfalse), &0)
                            && (*Int32BinopMatcher::right(mvfalse)).base.base.Equals(vtrue)
                        {
                            // We might now be able to further reduce the {merge} node.
                            AdvancedReducer::Revisit(this as *mut AdvancedReducer, merge);
                            if MachineOperatorBuilder::Word32Select(Self::machine(this)).IsSupported() {
                                // Select positive value with conditional move if is supported.
                                // If {vfalse}'s left input (0) is wrapped in a value identity
                                // (e.g. TypeGuard pinned inside {if_false}), we cannot reuse
                                // {vfalse} directly at {merge} as doing so would hoist it out of
                                // {if_false}. Create a fresh Int32Sub using the unwrapped
                                // constant instead.
                                let mut false_value = vfalse;
                                if NodeProperties::IsValueIdentity(
                                    (*Int32BinopMatcher::left(mvfalse)).base.base.node(),
                                    std::ptr::null_mut::<*mut Node>(),
                                ) {
                                    let zero = TFGraph::NewNode(
                                        Self::graph(this),
                                        CommonOperatorBuilder::Int32Constant(Self::common(this), 0),
                                    );
                                    false_value = TFGraph::NewNode_Node_ptr_Node_ptr(
                                        Self::graph(this),
                                        MachineOperatorBuilder::Int32Sub(Self::machine(this)),
                                        zero,
                                        vtrue,
                                    );
                                }
                                let abs = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                    Self::graph(this),
                                    MachineOperatorBuilder::Word32Select(Self::machine(this)).op(),
                                    cond,
                                    vtrue,
                                    false_value,
                                );
                                return AdvancedReducer::Replace(abs);
                            } else {
                                // Generate absolute integer value.
                                //
                                //    let sign = input >> 31 in
                                //    (input ^ sign) - sign
                                let sign = TFGraph::NewNode_Node_ptr_Node_ptr(
                                    Self::graph(this),
                                    MachineOperatorBuilder::Word32Sar(Self::machine(this)),
                                    vtrue,
                                    TFGraph::NewNode(
                                        Self::graph(this),
                                        CommonOperatorBuilder::Int32Constant(Self::common(this), 31),
                                    ),
                                );
                                let abs = TFGraph::NewNode_Node_ptr_Node_ptr(
                                    Self::graph(this),
                                    MachineOperatorBuilder::Int32Sub(Self::machine(this)),
                                    TFGraph::NewNode_Node_ptr_Node_ptr(
                                        Self::graph(this),
                                        MachineOperatorBuilder::Word32Xor(Self::machine(this)),
                                        vtrue,
                                        sign,
                                    ),
                                    sign,
                                );
                                return AdvancedReducer::Replace(abs);
                            }
                        }
                    }
                }
            }
        }
        let value = inputs.op_index(0);
        for i in 1..value_input_count {
            let input = inputs.op_index(i);
            if input == node {
                // Ignore redundant inputs.
                continue;
            }
            if input != value {
                return Reducer::NoChange();
            }
        }
        // We might now be able to further reduce the {merge} node.
        AdvancedReducer::Revisit(this as *mut AdvancedReducer, merge);
        AdvancedReducer::Replace(value)
    }

    pub unsafe fn ReduceReturn(this: *mut Self, node: *mut Node) -> Reduction {
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        // TODO(mslekova): Port this to Turboshaft.
        if Node::opcode(effect) == IrOpcode::kCheckpoint {
            // Any {Return} node can never be used to insert a deoptimization point,
            // hence checkpoints can be cut out of the effect chain flowing into it.
            effect = NodeProperties::GetEffectInput(effect, 0);
            NodeProperties::ReplaceEffectInput(node, effect, 0);
            return Reducer::Changed(node).FollowedBy(Self::ReduceReturn(this, node));
        }
        // TODO(ahaas): Extend the reduction below to multiple return values.
        if ValueInputCountOfReturn(Node::op(node)) != 1 {
            return Reducer::NoChange();
        }
        let pop_count = NodeProperties::GetValueInput(node, 0);
        let value = NodeProperties::GetValueInput(node, 1);
        let control = NodeProperties::GetControlInput(node, 0);
        if Node::opcode(value) == IrOpcode::kPhi
            && NodeProperties::GetControlInput(value, 0) == control
            && Node::opcode(control) == IrOpcode::kMerge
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

            // Now the effect input to the {Return} node can be either an {EffectPhi}
            // hanging off the same {Merge}, or the effect chain doesn't depend on the
            // {Phi} or the {Merge}, in which case we know that the effect input must
            // somehow dominate all merged branches.

            let control_inputs = Node::inputs(control);
            let value_inputs = Node::inputs(value);
            if Node::OwnedBy_Node_ptr(control, node, value) && Node::OwnedBy(value, node) {
                for i in 0..control_inputs.count() {
                    // Create a new {Return} and connect it to {end}. We don't need to mark
                    // {end} as revisit, because we mark {node} as {Dead} below, which was
                    // previously connected to {end}, so we know for sure that at some point
                    // the reducer logic will visit {end} again.
                    let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
                        Self::graph(this),
                        Node::op(node),
                        pop_count,
                        value_inputs.op_index(i),
                        effect,
                        control_inputs.op_index(i),
                    );
                    AdvancedReducer::MergeControlToEnd(
                        this as *mut AdvancedReducer,
                        Self::graph(this),
                        Self::common(this),
                        ret_,
                    );
                }
                // Mark the Merge {control} and Return {node} as {dead}.
                AdvancedReducer::Replace_Node_ptr_Node_ptr(this as *mut AdvancedReducer, control, Self::dead(this));
                return AdvancedReducer::Replace(Self::dead(this));
            } else if Node::opcode(effect) == IrOpcode::kEffectPhi
                && NodeProperties::GetControlInput(effect, 0) == control
            {
                let effect_inputs = Node::inputs(effect);
                for i in 0..control_inputs.count() {
                    // Create a new {Return} and connect it to {end}. We don't need to mark
                    // {end} as revisit, because we mark {node} as {Dead} below, which was
                    // previously connected to {end}, so we know for sure that at some point
                    // the reducer logic will visit {end} again.
                    let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
                        Self::graph(this),
                        Node::op(node),
                        pop_count,
                        value_inputs.op_index(i),
                        effect_inputs.op_index(i),
                        control_inputs.op_index(i),
                    );
                    AdvancedReducer::MergeControlToEnd(
                        this as *mut AdvancedReducer,
                        Self::graph(this),
                        Self::common(this),
                        ret_,
                    );
                }
                // Mark the Merge {control} and Return {node} as {dead}.
                AdvancedReducer::Replace_Node_ptr_Node_ptr(this as *mut AdvancedReducer, control, Self::dead(this));
                return AdvancedReducer::Replace(Self::dead(this));
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceSelect(this: *mut Self, node: *mut Node) -> Reduction {
        let cond = Node::InputAt(node, 0);
        let vtrue = Node::InputAt(node, 1);
        let vfalse = Node::InputAt(node, 2);
        if vtrue == vfalse {
            return AdvancedReducer::Replace(vtrue);
        }
        match Self::DecideCondition(this, cond, (*this).default_branch_semantics_) {
            decision::kTrue => return AdvancedReducer::Replace(vtrue),
            decision::kFalse => return AdvancedReducer::Replace(vfalse),
            decision::kUnknown => {}
            _ => {}
        }
        // The following optimization tries to replace `select(0 < v ? v : 0 - v)` by
        // `fabs(v)`.
        // TODO(dmercadier): it seems that these optimizations never kick in. While
        // keeping them doesn't cost too much, we could consider removing them to
        // simplify the code and not maintain unused pieces of code.
        match Node::opcode(cond) {
            IrOpcode::kFloat32LessThan => {
                rt::local!(mcond, Float32BinopMatcher);
                Float32BinopMatcher::compiler_ctor_Node_ptr_b6581(mcond, cond);
                if FloatMatcher::<f32, 30>::Is(Float32BinopMatcher::left(mcond), &(0.0f64 as f32))
                    && (*Float32BinopMatcher::right(mcond)).base.base.Equals(vtrue)
                    && Node::opcode(vfalse) == IrOpcode::kFloat32Sub
                {
                    rt::local!(mvfalse, Float32BinopMatcher);
                    Float32BinopMatcher::compiler_ctor_Node_ptr_b6581(mvfalse, vfalse);
                    if FloatMatcher::<f32, 30>::IsZero(Float32BinopMatcher::left(mvfalse))
                        && (*Float32BinopMatcher::right(mvfalse)).base.base.Equals(vtrue)
                    {
                        return Self::Change(
                            this,
                            node,
                            MachineOperatorBuilder::Float32Abs(Self::machine(this)),
                            vtrue,
                        );
                    }
                }
            }
            IrOpcode::kFloat64LessThan => {
                rt::local!(mcond, BinopMatcher<Float64Matcher, 18>);
                BinopMatcher::<Float64Matcher, 18>::compiler_ctor_Node_ptr_074c4(mcond, cond);
                if Float64Matcher::Is(BinopMatcher::<Float64Matcher, 18>::left(mcond), &0.0)
                    && (*BinopMatcher::<Float64Matcher, 18>::right(mcond)).base.base.Equals(vtrue)
                    && Node::opcode(vfalse) == IrOpcode::kFloat64Sub
                {
                    rt::local!(mvfalse, BinopMatcher<Float64Matcher, 18>);
                    BinopMatcher::<Float64Matcher, 18>::compiler_ctor_Node_ptr_074c4(mvfalse, vfalse);
                    if Float64Matcher::IsZero(BinopMatcher::<Float64Matcher, 18>::left(mvfalse))
                        && (*BinopMatcher::<Float64Matcher, 18>::right(mvfalse)).base.base.Equals(vtrue)
                    {
                        return Self::Change(
                            this,
                            node,
                            MachineOperatorBuilder::Float64Abs(Self::machine(this)),
                            vtrue,
                        );
                    }
                }
            }
            _ => {}
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceSwitch(this: *mut Self, node: *mut Node) -> Reduction {
        let switched_value = Node::InputAt(node, 0);
        let control = Node::InputAt(node, 1);
        // Attempt to constant match the switched value against the IfValue cases. If
        // no case matches, then use the IfDefault. We don't bother marking
        // non-matching cases as dead code (same for an unused IfDefault), because the
        // Switch itself will be marked as dead code.
        let mswitched = IntMatcher::<i32, 27>::compiler_new_Node_ptr_ebc54(switched_value);
        if mswitched.base.compiler_HasResolvedValue_const_a8ed3() {
            let mut matched = false;
            let projection_count = Operator::ControlOutputCount(Node::op(node)) as usize;
            let projections =
                Zone::internal_AllocateArray_usize_115_76b27::<*mut Node>((*this).zone_, projection_count);
            NodeProperties::CollectControlProjections(node, projections, projection_count);
            for i in 0..projection_count.wrapping_sub(1) {
                let if_value = *projections.add(i);
                let p = IfValueParametersOf(Node::op(if_value));
                if (*p).value()
                    == *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(&raw const mswitched.base)
                {
                    matched = true;
                    AdvancedReducer::Replace_Node_ptr_Node_ptr(this as *mut AdvancedReducer, if_value, control);
                    break;
                }
            }
            if !matched {
                let if_default = *projections.add(projection_count.wrapping_sub(1));
                AdvancedReducer::Replace_Node_ptr_Node_ptr(this as *mut AdvancedReducer, if_default, control);
            }
            return AdvancedReducer::Replace(Self::dead(this));
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceStaticAssert(this: *mut Self, node: *mut Node) -> Reduction {
        let cond = Node::InputAt(node, 0);
        let decision = Self::DecideCondition(this, cond, (*this).default_branch_semantics_);
        if decision == decision::kTrue {
            AdvancedReducer::RelaxEffectsAndControls(this as *mut AdvancedReducer, node);
            Reducer::Changed(node)
        } else {
            Reducer::NoChange()
        }
    }

    pub unsafe fn ReduceTrapConditional(this: *mut Self, trap: *mut Node) -> Reduction {
        let trapping_condition = Node::opcode(trap) == IrOpcode::kTrapIf;
        let cond = Node::InputAt(trap, 0);
        let decision = Self::DecideCondition(this, cond, (*this).default_branch_semantics_);
        if decision == decision::kUnknown {
            Reducer::NoChange()
        } else if (decision == decision::kTrue) == trapping_condition {
            // This will always trap. Mark its outputs as dead and connect it to
            // graph()->end().
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                trap,
                Self::dead(this),
                Self::dead(this),
                Self::dead(this),
            );
            let control = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Throw(Self::common(this)),
                trap,
                trap,
            );
            AdvancedReducer::MergeControlToEnd(
                this as *mut AdvancedReducer,
                Self::graph(this),
                Self::common(this),
                control,
            );
            Reducer::Changed(trap)
        } else {
            // This will not trap, remove it by relaxing effect/control.
            let control = NodeProperties::GetControlInput(trap, 0);
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                trap,
                Self::dead(this),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            Node::Kill(trap);
            // The argument below is irrelevant, picked {control} for debugging.
            AdvancedReducer::Replace(control)
        }
    }

    pub unsafe fn Change(this: *mut Self, node: *mut Node, op: *const Operator, a: *mut Node) -> Reduction {
        Node::ReplaceInput(node, 0, a);
        Node::TrimInputCount(node, 1);
        NodeProperties::ChangeOp(node, op);
        Reducer::Changed(node)
    }

    pub unsafe fn Change_Node_ptr(
        this: *mut Self,
        node: *mut Node,
        op: *const Operator,
        a: *mut Node,
        b: *mut Node,
    ) -> Reduction {
        Node::ReplaceInput(node, 0, a);
        Node::ReplaceInput(node, 1, b);
        Node::TrimInputCount(node, 2);
        NodeProperties::ChangeOp(node, op);
        Reducer::Changed(node)
    }
}

/// Performs strength reduction on nodes that have common operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducer {
    pub base: AdvancedReducer,
    pub graph_: *mut TFGraph,
    pub broker_: *mut JSHeapBroker,
    pub common_: *mut CommonOperatorBuilder,
    pub machine_: *mut MachineOperatorBuilder,
    pub dead_: *mut Node,
    pub zone_: *mut Zone,
    pub default_branch_semantics_: BranchSemantics,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducer_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducer),
    pub delete: unsafe fn(*mut CommonOperatorReducer),
    pub reducer_name: unsafe fn(*const CommonOperatorReducer) -> *const i8,
    pub Finalize: unsafe fn(*mut CommonOperatorReducer),
    pub Reduce: unsafe fn(*mut CommonOperatorReducer, *mut Node) -> Reduction,
}

pub static CommonOperatorReducer_VTABLE: rt::Const<(rt::VTable<CommonOperatorReducer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonOperatorReducer_vtable {
            destroy: CommonOperatorReducer::dtor,
            delete: |p0| unsafe {
                CommonOperatorReducer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: CommonOperatorReducer::reducer_name,
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: CommonOperatorReducer::Reduce,
        },
    },));

impl CommonOperatorReducer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"CommonOperatorReducer".as_ptr() }

    #[inline]
    pub unsafe fn BranchSemanticsOf(this: *mut Self, branch: *const Node) -> BranchSemantics {
        let bs = (*BranchParametersOf(Node::op(branch))).semantics();
        if bs != branch_semantics::kUnspecified {
            return bs;
        }
        (*this).default_branch_semantics_
    }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { (*this).graph_ }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_ }

    #[inline]
    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder { (*this).common_ }

    #[inline]
    pub unsafe fn machine(this: *const Self) -> *mut MachineOperatorBuilder { (*this).machine_ }

    #[inline]
    pub unsafe fn dead(this: *const Self) -> *mut Node { (*this).dead_ }
}
