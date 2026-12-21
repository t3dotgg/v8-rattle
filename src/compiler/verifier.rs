// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/verifier.cc, src/compiler/verifier.h

use crate::lib::ostream::print_str;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_eq_3, check_ge, check_gt, check_le, check_lt, check_ne, check_not_null,
    check_null, unreachable, v8_fatal,
};
use crate::src::common::globals::MAX_SAFE_INTEGER;
use crate::src::compiler::all_nodes::AllNodes;
use crate::src::compiler::common_operator::{
    BranchSemantics, FrameState, StartNode, branch_parameters_of, if_value_parameters_of, parameter_index_of,
    projection_index_of, select_parameters_of, type_guard_type_of,
};
use crate::src::compiler::frame_states::FrameStateType;
use crate::src::compiler::js_operator::{
    define_named_own_property_parameters_of, feedback_parameter_of, load_global_parameters_of, property_access_of,
    store_global_parameters_of,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue, print_ir_opcode_value};
use crate::src::compiler::operator::{OperatorProperty, print_operator};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::schedule::{BasicBlock, BasicBlockId, Schedule};
use crate::src::compiler::state_values_utils::StateValuesAccess;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::{Type, print_type};
use crate::src::compiler::type_cache::TypeCache;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::utils::bit_vector::BitVector;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneQueue, ZoneVector};
use rt::{Place as _, Ptr, Text as _};

/// Verifies properties of a graph, such as the well-formedness of inputs to
/// each node, etc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Verifier {
    pub _empty: u8,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VerifierTyping {
    TYPED,
    UNTYPED,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CheckInputs {
    ValuesOnly,
    All,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VerifierCodeType {
    Default,
    Wasm,
}

/// Verifies properties of a schedule, such as dominance, phi placement, etc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleVerifier {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifierVisitor {
    pub zone: Ptr<Zone>,
    pub typing: VerifierTyping,
    pub check_inputs: CheckInputs,
    pub code_type: VerifierCodeType,
}

impl VerifierVisitor {
    #[inline]
    pub unsafe fn new(
        z: Ptr<Zone>,
        typed: VerifierTyping,
        check_inputs: CheckInputs,
        code_type: VerifierCodeType,
    ) -> Self {
        Self { zone: z, typing: typed, check_inputs, code_type }
    }

    #[inline]
    pub unsafe fn check_not_typed(&self, node: Ptr<Node>) {
        // Verification of simplified lowering sets types of many additional nodes.
        if V8_FLAGS.verify_simplified_lowering.to_value() {
            return;
        }
        if NodeProperties::is_typed(node) {
            rt::object!(str_ = ostringstream::construct());
            print_str(
                print_operator(
                    print_str(print_str(str_.cast(), c"TypeError: node #".p()).shl_u32(node.id()), c":".p()),
                    node.op(),
                ),
                c" should never have a type".p(),
            );
            {
                rt::temp!(t, string);
                str_.str(t.p());
                v8_fatal(c"%s".p(), rt::va!(t.live().c_str()))
            }
        }
    }

    #[inline]
    pub unsafe fn check_type_is(&self, node: Ptr<Node>, type_: Type) {
        if matches!(self.typing, VerifierTyping::TYPED) && !NodeProperties::get_type(node).is(type_) {
            rt::object!(str_ = ostringstream::construct());
            print_type(
                print_str(
                    print_type(
                        print_str(
                            print_operator(
                                print_str(
                                    print_str(str_.cast(), c"TypeError: node #".p()).shl_u32(node.id()),
                                    c":".p(),
                                ),
                                node.op(),
                            ),
                            c" type ".p(),
                        ),
                        NodeProperties::get_type(node),
                    ),
                    c" is not ".p(),
                ),
                type_,
            );
            {
                rt::temp!(t, string);
                str_.str(t.p());
                v8_fatal(c"%s".p(), rt::va!(t.live().c_str()))
            }
        }
    }

    #[inline]
    pub unsafe fn check_value_input_is(&self, node: Ptr<Node>, i: i32, type_: Type) {
        let input = NodeProperties::get_value_input(node, i);
        if matches!(self.typing, VerifierTyping::TYPED) && !NodeProperties::get_type(input).is(type_) {
            rt::object!(str_ = ostringstream::construct());
            print_type(
                print_str(
                    print_type(
                        print_str(
                            print_str(
                                print_str(
                                    print_ir_opcode_value(
                                        print_str(
                                            print_str(
                                                print_operator(
                                                    print_str(
                                                        print_str(str_.cast(), c"TypeError: node #".p())
                                                            .shl_u32(node.id()),
                                                        c":".p(),
                                                    ),
                                                    node.op(),
                                                ),
                                                c"(input @".p(),
                                            )
                                            .shl_i32(i),
                                            c" = ".p(),
                                        ),
                                        input.opcode(),
                                    ),
                                    c":".p(),
                                ),
                                input.op().mnemonic(),
                            ),
                            c") type ".p(),
                        ),
                        NodeProperties::get_type(input),
                    ),
                    c" is not ".p(),
                ),
                type_,
            );
            {
                rt::temp!(t, string);
                str_.str(t.p());
                v8_fatal(c"%s".p(), rt::va!(t.live().c_str()))
            }
        }
    }

    #[inline]
    pub unsafe fn check_output(&self, node: Ptr<Node>, use_: Ptr<Node>, count: i32, kind: Ptr<i8>) {
        if count <= 0 {
            rt::object!(str_ = ostringstream::construct());
            print_operator(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_operator(
                                    print_str(
                                        print_str(str_.cast(), c"GraphError: node #".p()).shl_u32(node.id()),
                                        c":".p(),
                                    ),
                                    node.op(),
                                ),
                                c" does not produce ".p(),
                            ),
                            kind,
                        ),
                        c" output used by node #".p(),
                    )
                    .shl_u32(use_.id()),
                    c":".p(),
                ),
                use_.op(),
            );
            {
                rt::temp!(t, string);
                str_.str(t.p());
                v8_fatal(c"%s".p(), rt::va!(t.live().c_str()))
            }
        }
    }

    pub unsafe fn check_switch(&self, node: Ptr<Node>, all: Ptr<AllNodes>) {
        // Count the number of {IfValue} uses.
        let mut case_count: i32 = 0;
        let mut expect_default = true;
        // Data structure to check that each {IfValue} has a unique value.
        rt::scoped!(UnorderedSetI32EqualTo, if_value_parameters = UnorderedSetI32EqualTo::new());
        let uses = node.uses();
        let begin = uses.begin();
        let end = uses.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            check!(all.is_live(use_), c"all.IsLive(use)");
            match use_.opcode() {
                IrOpcodeValue::IfValue => {
                    // Check if each value is unique.
                    check!(
                        if_value_parameters
                            .emplace::<i32>(Ptr::to(&mut if_value_parameters_of(use_.op()).value()))
                            .second,
                        c"if_value_parameters.emplace(IfValueParametersOf(use->op()).value()) .second"
                    );
                    case_count = case_count.wrapping_add(1);
                }
                IrOpcodeValue::IfDefault => {
                    // We expect exactly one {IfDefault}.
                    check!(expect_default, c"expect_default");
                    expect_default = false;
                }
                _ => {
                    v8_fatal(
                        c"Switch #%d illegally used by #%d:%s".p(),
                        rt::va!(node.id(), use_.id(), use_.op().mnemonic()),
                    );
                }
            }
            begin.inc();
        }
        check!(!expect_default, c"!expect_default");
        // + 1 because of the one {IfDefault}.
        check_eq!(
            node.op().control_output_count(),
            case_count.wrapping_add(1),
            c"node->op()->ControlOutputCount() == case_count + 1"
        );
        self.check_not_typed(node);
    }

    pub unsafe fn check(&self, node: Ptr<Node>, all: Ptr<AllNodes>) {
        let value_count = node.op().value_input_count();
        let context_count = OperatorProperties::get_context_input_count(node.op());
        let frame_state_count = OperatorProperties::get_frame_state_input_count(node.op());
        let effect_count = node.op().effect_input_count();
        let control_count = node.op().control_input_count();
        // Verify number of inputs matches up.
        let mut input_count = value_count.wrapping_add(context_count).wrapping_add(frame_state_count);
        if matches!(self.check_inputs, CheckInputs::All) {
            input_count = input_count.wrapping_add(effect_count.wrapping_add(control_count));
        }
        check_eq!(input_count, node.input_count(), c"input_count == node->InputCount()");
        // If this node has any effect outputs, make sure that it is
        // consumed as an effect input somewhere else.
        if node.op().effect_output_count() > 0 {}
        // Verify that frame state has been inserted for the nodes that need it.
        for _ in 0..frame_state_count {
            let frame_state = NodeProperties::get_frame_state_input(node);
            // FrameState uses Start as a sentinel.
            rt::check!(matches!(frame_state.opcode(), IrOpcodeValue::FrameState) || (matches!(node.opcode(), IrOpcodeValue::FrameState) && matches!(frame_state.opcode(), IrOpcodeValue::Start)), v8_fatal, c"frame_state->opcode() == IrOpcode::kFrameState || (node->opcode() == IrOpcode::kFrameState && frame_state->opcode() == IrOpcode::kStart)");
        }
        // Verify all value inputs actually produce a value.
        for i in 0..value_count {
            let value = NodeProperties::get_value_input(node, i);
            self.check_output(value, node, value.op().value_output_count(), c"value".p());
            // Verify that only parameters and projections can have input nodes with
            // multiple outputs.
            check!(matches!(node.opcode(), IrOpcodeValue::Parameter) || matches!(node.opcode(), IrOpcodeValue::Projection) || value.op().value_output_count() <= 1, c"node->opcode() == IrOpcode::kParameter || node->opcode() == IrOpcode::kProjection || value->op()->ValueOutputCount() <= 1");
        }
        // Verify all context inputs are value nodes.
        for _ in 0..context_count {
            let context = NodeProperties::get_context_input(node);
            self.check_output(context, node, context.op().value_output_count(), c"context".p());
        }
        if matches!(self.check_inputs, CheckInputs::All) {
            // Verify all effect inputs actually have an effect.
            for _ in 0..effect_count {
                let effect = NodeProperties::get_effect_input(node, 0);
                self.check_output(effect, node, effect.op().effect_output_count(), c"effect".p());
            }
            // Verify all control inputs are control nodes.
            for i in 0..control_count {
                let control = NodeProperties::get_control_input(node, i);
                self.check_output(control, node, control.op().control_output_count(), c"control".p());
            }
            // Verify that nodes that can throw either have both IfSuccess/IfException
            // projections as the only control uses or no projections at all.
            if !node.op().has_property(OperatorProperty::NoThrow) {
                let mut discovered_if_exception: Ptr<Node> = Ptr::null();
                let mut discovered_if_success: Ptr<Node> = Ptr::null();
                let mut discovered_direct_use: Ptr<Node> = Ptr::null();
                let mut total_number_of_control_uses: i32 = 0;
                let range = node.use_edges();
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    'next: {
                        let edge = begin.deref();
                        if !NodeProperties::is_control_edge(edge) {
                            break 'next;
                        }
                        total_number_of_control_uses = total_number_of_control_uses.wrapping_add(1);
                        let control_use = edge.from();
                        if matches!(control_use.opcode(), IrOpcodeValue::IfSuccess) {
                            // Only one allowed.
                            rt::check!(
                                discovered_if_success.is_null(),
                                v8_fatal,
                                c"(discovered_if_success) == nullptr"
                            );
                            discovered_if_success = control_use;
                        } else if matches!(control_use.opcode(), IrOpcodeValue::IfException) {
                            // Only one allowed.
                            rt::check!(
                                discovered_if_exception.is_null(),
                                v8_fatal,
                                c"(discovered_if_exception) == nullptr"
                            );
                            discovered_if_exception = control_use;
                        } else {
                            discovered_direct_use = control_use;
                        }
                    }
                    begin.inc();
                }
                if !discovered_if_success.is_null() && discovered_if_exception.is_null() {
                    v8_fatal(
                        c"#%d:%s should be followed by IfSuccess/IfException, but is only followed by single #%d:%s"
                            .p(),
                        rt::va!(
                            node.id(),
                            node.op().mnemonic(),
                            discovered_if_success.id(),
                            discovered_if_success.op().mnemonic()
                        ),
                    );
                }
                if !discovered_if_exception.is_null() && discovered_if_success.is_null() {
                    v8_fatal(
                        c"#%d:%s should be followed by IfSuccess/IfException, but is only followed by single #%d:%s"
                            .p(),
                        rt::va!(
                            node.id(),
                            node.op().mnemonic(),
                            discovered_if_exception.id(),
                            discovered_if_exception.op().mnemonic()
                        ),
                    );
                }
                if (!discovered_if_success.is_null() || !discovered_if_exception.is_null())
                    && total_number_of_control_uses != 2
                {
                    v8_fatal(c"#%d:%s if followed by IfSuccess/IfException, there should be no direct control uses, but direct use #%d:%s was found".p(), rt::va!(node.id(), node.op().mnemonic(), discovered_direct_use.id(), discovered_direct_use.op().mnemonic()));
                }
            }
        }
        match node.opcode() {
            IrOpcodeValue::Start => {
                // Start has no inputs.
                check_eq!(0, input_count, c"0 == input_count");
                // Type is a tuple.
                // TODO(rossberg): Multiple outputs are currently typed as Internal.
                self.check_type_is(node, Type::internal());
                // Check that parameters are unique. We need this because the register
                // allocator gets confused when there are two identical parameters which
                // are both hard-assigned to the same register (such as the instance
                // parameter in wasm).
                rt::scoped!(UnorderedSetI32EqualTo, param_indices = UnorderedSetI32EqualTo::new());
                let range = node.uses();
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let use_ = begin.deref();
                    if all.is_live(use_) && matches!(use_.opcode(), IrOpcodeValue::Parameter) {
                        let index = parameter_index_of(use_.op());
                        check_eq_3!(param_indices.count(index.p()), 0, c"param_indices.count(index) == 0");
                        param_indices.insert_copy(index.p());
                    }
                    begin.inc();
                }
            }
            IrOpcodeValue::End => {
                // End has no outputs.
                check_eq!(0, node.op().value_output_count(), c"0 == node->op()->ValueOutputCount()");
                check_eq!(0, node.op().effect_output_count(), c"0 == node->op()->EffectOutputCount()");
                check_eq!(0, node.op().control_output_count(), c"0 == node->op()->ControlOutputCount()");
                // All inputs are graph terminators.
                let range = node.inputs();
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let input = begin.deref();
                    check!(
                        IrOpcode::is_graph_terminator(input.opcode()),
                        c"IrOpcode::IsGraphTerminator(input->opcode())"
                    );
                    begin.inc();
                }
                self.check_not_typed(node);
            }
            IrOpcodeValue::Dead => {
                // Dead is never connected to the graph.
                unreachable!();
            }
            IrOpcodeValue::DeadValue => {
                self.check_value_input_is(node, 0, Type::none());
                check_ne!(
                    NodeProperties::get_value_input(node, 0),
                    node,
                    c"NodeProperties::GetValueInput(node, 0) != node"
                );
                self.check_type_is(node, Type::none());
            }
            IrOpcodeValue::Unreachable => {
                self.check_type_is(node, Type::none());
                let range = node.use_edges();
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let edge = begin.deref();
                    let use_ = edge.from();
                    if NodeProperties::is_value_edge(edge) && all.is_live(use_) {
                        // {Unreachable} nodes can only be used by {DeadValue}, because they
                        // don't actually produce a value.
                        let _cmp = matches!(use_.opcode(), IrOpcodeValue::DeadValue);
                        rt::check!(_cmp, v8_fatal, c"IrOpcode::kDeadValue == use->opcode()");
                    }
                    begin.inc();
                }
            }
            IrOpcodeValue::Branch => {
                // Branch uses are if_true and if_false.
                let mut count_true: i32 = 0;
                let mut count_false: i32 = 0;
                let range = node.uses();
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let use_ = begin.deref();
                    check!(all.is_live(use_) && (matches!(use_.opcode(), IrOpcodeValue::IfTrue) || matches!(use_.opcode(), IrOpcodeValue::IfFalse)), c"all.IsLive(use) && (use->opcode() == IrOpcode::kIfTrue || use->opcode() == IrOpcode::kIfFalse)");
                    if matches!(use_.opcode(), IrOpcodeValue::IfTrue) {
                        count_true = count_true.wrapping_add(1);
                    }
                    if matches!(use_.opcode(), IrOpcodeValue::IfFalse) {
                        count_false = count_false.wrapping_add(1);
                    }
                    begin.inc();
                }
                check_eq!(1, count_true, c"1 == count_true");
                check_eq!(1, count_false, c"1 == count_false");
                match branch_parameters_of(node.op()).semantics() {
                    BranchSemantics::JS | BranchSemantics::Unspecified => {
                        // The condition must be a Boolean.
                        self.check_value_input_is(node, 0, Type::boolean());
                    }
                    BranchSemantics::Machine => {
                        self.check_value_input_is(node, 0, Type::machine());
                    }
                }
                self.check_not_typed(node);
            }
            IrOpcodeValue::IfTrue | IrOpcodeValue::IfFalse => {
                let control = NodeProperties::get_control_input(node, 0);
                let _cmp = matches!(control.opcode(), IrOpcodeValue::Branch);
                rt::check!(_cmp, v8_fatal, c"IrOpcode::kBranch == control->opcode()");
                self.check_not_typed(node);
            }
            IrOpcodeValue::IfSuccess => {
                // if_success and if_exception continuation only on throwing nodes.
                let input = NodeProperties::get_control_input(node, 0);
                check!(
                    !input.op().has_property(OperatorProperty::NoThrow),
                    c"!input->op()->HasProperty(Operator::kNoThrow)"
                );
                self.check_not_typed(node);
            }
            IrOpcodeValue::IfException => {
                // if_success and if_exception continuation only on throwing nodes.
                let input = NodeProperties::get_control_input(node, 0);
                check!(
                    !input.op().has_property(OperatorProperty::NoThrow),
                    c"!input->op()->HasProperty(Operator::kNoThrow)"
                );
                self.check_type_is(node, Type::any());
            }
            IrOpcodeValue::Switch => {
                self.check_switch(node, all);
            }
            IrOpcodeValue::IfValue | IrOpcodeValue::IfDefault => {
                let _cmp = matches!(NodeProperties::get_control_input(node, 0).opcode(), IrOpcodeValue::Switch);
                rt::check!(_cmp, v8_fatal, c"IrOpcode::kSwitch == NodeProperties::GetControlInput(node)->opcode()");
                self.check_not_typed(node);
            }
            IrOpcodeValue::Loop => {
                check_eq!(control_count, input_count, c"control_count == input_count");
                self.check_not_typed(node);
                // All loops need to be connected to a {Terminate} node to ensure they
                // stay connected to the graph end.
                let mut has_terminate = false;
                let range = node.uses();
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let use_ = begin.deref();
                    if all.is_live(use_) && matches!(use_.opcode(), IrOpcodeValue::Terminate) {
                        has_terminate = true;
                        break;
                    }
                    begin.inc();
                }
                check!(has_terminate, c"has_terminate");
            }
            IrOpcodeValue::Merge => {
                check_eq!(control_count, input_count, c"control_count == input_count");
                self.check_not_typed(node);
            }
            IrOpcodeValue::DeoptimizeIf
            | IrOpcodeValue::DeoptimizeUnless
            | IrOpcodeValue::Plug
            | IrOpcodeValue::TrapIf
            | IrOpcodeValue::TrapUnless
            | IrOpcodeValue::Assert => {
                self.check_not_typed(node);
            }
            IrOpcodeValue::Deoptimize | IrOpcodeValue::Return | IrOpcodeValue::Throw => {
                // Deoptimize, Return and Throw uses are End.
                let range = node.uses();
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let use_ = begin.deref();
                    if all.is_live(use_) {
                        let _cmp = matches!(use_.opcode(), IrOpcodeValue::End);
                        rt::check!(_cmp, v8_fatal, c"IrOpcode::kEnd == use->opcode()");
                    }
                    begin.inc();
                }
                self.check_not_typed(node);
            }
            IrOpcodeValue::Terminate => {
                // Terminates take one loop and effect.
                check_eq!(1, control_count, c"1 == control_count");
                check_eq!(1, effect_count, c"1 == effect_count");
                check_eq!(2, input_count, c"2 == input_count");
                let _cmp = matches!(NodeProperties::get_control_input(node, 0).opcode(), IrOpcodeValue::Loop);
                rt::check!(_cmp, v8_fatal, c"IrOpcode::kLoop == NodeProperties::GetControlInput(node)->opcode()");
                // Terminate uses are End.
                let range = node.uses();
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let use_ = begin.deref();
                    if all.is_live(use_) {
                        let _cmp = matches!(use_.opcode(), IrOpcodeValue::End);
                        rt::check!(_cmp, v8_fatal, c"IrOpcode::kEnd == use->opcode()");
                    }
                    begin.inc();
                }
                self.check_not_typed(node);
            }
            // Common operators
            // ----------------
            IrOpcodeValue::Parameter => {
                // Parameters have the start node as inputs.
                check_eq!(1, input_count, c"1 == input_count");
                // Parameter has an input that produces enough values.
                let index = parameter_index_of(node.op());
                let start = StartNode::new(NodeProperties::get_value_input(node, 0));
                // Currently, parameter indices start at -1 instead of 0.
                check_le!(-1, index, c"-1 <= index");
                check_le!(
                    index,
                    start.last_parameter_index_maybe_non_standard_layout(),
                    c"index <= start.LastParameterIndex_MaybeNonStandardLayout()"
                );
                self.check_type_is(node, Type::any());
            }
            // TODO(turbofan): rename word32_constant?
            IrOpcodeValue::Int32Constant | IrOpcodeValue::Int64Constant => {
                // TODO(turbofan): rename word64_constant?
                // Constants have no inputs.
                check_eq!(0, input_count, c"0 == input_count");
                // Wasm numeric constants have types. However, since wasm only gets
                // verified in untyped mode, we do not need to check that the types match.
                // TODO(manoskouk): Verify the type if wasm runs in typed mode.
                if !matches!(self.code_type, VerifierCodeType::Wasm) {
                    self.check_type_is(node, Type::machine());
                }
            }
            IrOpcodeValue::Float32Constant | IrOpcodeValue::Float64Constant => {
                // Constants have no inputs.
                check_eq!(0, input_count, c"0 == input_count");
                // Wasm numeric constants have types. However, since wasm only gets
                // verified in untyped mode, we do not need to check that the types match.
                // TODO(manoskouk): Verify the type if wasm runs in typed mode.
                if !matches!(self.code_type, VerifierCodeType::Wasm) {
                    self.check_not_typed(node);
                }
            }
            IrOpcodeValue::TaggedIndexConstant
            | IrOpcodeValue::RelocatableInt32Constant
            | IrOpcodeValue::RelocatableInt64Constant => {
                // Constants have no inputs.
                check_eq!(0, input_count, c"0 == input_count");
                self.check_not_typed(node);
            }
            IrOpcodeValue::NumberConstant => {
                // Constants have no inputs.
                check_eq!(0, input_count, c"0 == input_count");
                self.check_type_is(node, Type::number());
            }
            IrOpcodeValue::HeapConstant
            | IrOpcodeValue::CompressedHeapConstant
            | IrOpcodeValue::TrustedHeapConstant => {
                // Constants have no inputs.
                check_eq!(0, input_count, c"0 == input_count");
                self.check_type_is(node, Type::any());
            }
            IrOpcodeValue::ExternalConstant | IrOpcodeValue::PointerConstant => {
                // Constants have no inputs.
                check_eq!(0, input_count, c"0 == input_count");
                self.check_type_is(node, Type::external_pointer());
            }
            IrOpcodeValue::OsrValue => {
                // OSR values have a value and a control input.
                check_eq!(1, control_count, c"1 == control_count");
                check_eq!(1, input_count, c"1 == input_count");
                // Type is merged from other values in the graph and could be any.
                self.check_type_is(node, Type::any());
            }
            IrOpcodeValue::Projection => {
                // Projection has an input that produces enough values.
                let index = projection_index_of(node.op()) as i32;
                let input = NodeProperties::get_value_input(node, 0);
                check_gt!(input.op().value_output_count(), index, c"input->op()->ValueOutputCount() > index");
                self.check_type_is(node, Type::any());
            }
            IrOpcodeValue::Select => {
                check_eq!(0, effect_count, c"0 == effect_count");
                check_eq!(0, control_count, c"0 == control_count");
                check_eq!(3, value_count, c"3 == value_count");
                match select_parameters_of(node.op()).semantics() {
                    BranchSemantics::JS | BranchSemantics::Unspecified => {
                        // The condition must be a Boolean.
                        self.check_value_input_is(node, 0, Type::boolean());
                    }
                    BranchSemantics::Machine => {
                        self.check_value_input_is(node, 0, Type::machine());
                    }
                }
                self.check_type_is(node, Type::any());
            }
            IrOpcodeValue::Phi => {
                // Phi input count matches parent control node.
                check_eq!(0, effect_count, c"0 == effect_count");
                check_eq!(1, control_count, c"1 == control_count");
                let control = NodeProperties::get_control_input(node, 0);
                check_eq!(
                    value_count,
                    control.op().control_input_count(),
                    c"value_count == control->op()->ControlInputCount()"
                );
                check_eq!(input_count, 1i32.wrapping_add(value_count), c"input_count == 1 + value_count");
                // Type must be subsumed by all input types.
                // TODO(rossberg): for now at least, narrowing does not really hold.
                // for (int i = 0; i < value_count; ++i) {
                // CHECK(type_of(value_input(node, i))->Is(type_of(node)));
                // }
            }
            IrOpcodeValue::InductionVariablePhi => {
                // This is only a temporary node for the typer.
                unreachable!();
            }
            IrOpcodeValue::EffectPhi => {
                // effect_phi input count matches parent control node.
                check_eq!(0, value_count, c"0 == value_count");
                check_eq!(1, control_count, c"1 == control_count");
                let control = NodeProperties::get_control_input(node, 0);
                check_eq!(
                    effect_count,
                    control.op().control_input_count(),
                    c"effect_count == control->op()->ControlInputCount()"
                );
                check_eq!(input_count, 1i32.wrapping_add(effect_count), c"input_count == 1 + effect_count");
                // If the control input is a Merge, then make sure that at least one of
                // its usages is non-phi.
                if matches!(control.opcode(), IrOpcodeValue::Merge) {
                    let mut non_phi_use_found = false;
                    let range = control.uses();
                    let begin = range.begin();
                    let end = range.end();
                    while begin.ne(end) {
                        let use_ = begin.deref();
                        if all.is_live(use_)
                            && !matches!(use_.opcode(), IrOpcodeValue::EffectPhi)
                            && !matches!(use_.opcode(), IrOpcodeValue::Phi)
                        {
                            non_phi_use_found = true;
                        }
                        begin.inc();
                    }
                    check!(non_phi_use_found, c"non_phi_use_found");
                }
            }
            IrOpcodeValue::LoopExit => {
                check_eq!(2, control_count, c"2 == control_count");
                let loop_ = NodeProperties::get_control_input(node, 1);
                let _cmp = matches!(loop_.opcode(), IrOpcodeValue::Loop);
                rt::check!(_cmp, v8_fatal, c"IrOpcode::kLoop == loop->opcode()");
            }
            IrOpcodeValue::LoopExitValue => {
                check_eq!(1, control_count, c"1 == control_count");
                let loop_exit = NodeProperties::get_control_input(node, 0);
                let _cmp = matches!(loop_exit.opcode(), IrOpcodeValue::LoopExit);
                rt::check!(_cmp, v8_fatal, c"IrOpcode::kLoopExit == loop_exit->opcode()");
            }
            IrOpcodeValue::LoopExitEffect => {
                check_eq!(1, control_count, c"1 == control_count");
                let loop_exit = NodeProperties::get_control_input(node, 0);
                let _cmp = matches!(loop_exit.opcode(), IrOpcodeValue::LoopExit);
                rt::check!(_cmp, v8_fatal, c"IrOpcode::kLoopExit == loop_exit->opcode()");
            }
            IrOpcodeValue::Checkpoint => {
                self.check_not_typed(node);
            }
            IrOpcodeValue::BeginRegion => {
                // TODO(rossberg): what are the constraints on these?
            }
            IrOpcodeValue::FinishRegion => {
                // TODO(rossberg): what are the constraints on these?
                // Type must be subsumed by input type.
                if matches!(self.typing, VerifierTyping::TYPED) {
                    let val = NodeProperties::get_value_input(node, 0);
                    check!(
                        NodeProperties::get_type(val).is(NodeProperties::get_type(node)),
                        c"NodeProperties::GetType(val).Is(NodeProperties::GetType(node))"
                    );
                }
            }
            IrOpcodeValue::FrameState => {
                // TODO(jarin): what are the constraints on these?
                check_eq!(5, value_count, c"5 == value_count");
                check_eq!(0, control_count, c"0 == control_count");
                check_eq!(0, effect_count, c"0 == effect_count");
                check_eq!(6, input_count, c"6 == input_count");
                let state = FrameState::new(node);
                check!(matches!(state.parameters().opcode(), IrOpcodeValue::StateValues) || matches!(state.parameters().opcode(), IrOpcodeValue::TypedStateValues), c"state.parameters()->opcode() == IrOpcode::kStateValues || state.parameters()->opcode() == IrOpcode::kTypedStateValues");
                check!(matches!(state.locals().opcode(), IrOpcodeValue::StateValues) || matches!(state.locals().opcode(), IrOpcodeValue::TypedStateValues), c"state.locals()->opcode() == IrOpcode::kStateValues || state.locals()->opcode() == IrOpcode::kTypedStateValues");
                // Checks that the state input is empty for all but kInterpretedFunction
                // frames, where it should have size one.
                let func_info = state.frame_state_info().function_info();
                let _cmp = func_info.parameter_count() as usize == StateValuesAccess::new(state.parameters()).size();
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"func_info->parameter_count() == StateValuesAccess(state.parameters()).size()"
                );
                check_eq_2!(
                    func_info.local_count(),
                    StateValuesAccess::new(state.locals()).size(),
                    c"func_info->local_count() == StateValuesAccess(state.locals()).size()"
                );
                let accumulator = state.stack();
                if matches!(func_info.type_(), FrameStateType::UnoptimizedFunction) {
                    // The accumulator (input_at(2)) cannot be StateValues.
                    // It can be TypedStateValues (to signal the type) and it can have
                    // other Node types including that of the optimized_out HeapConstant.
                    let _cmp = !matches!(accumulator.opcode(), IrOpcodeValue::StateValues);
                    rt::check!(_cmp, v8_fatal, c"accumulator->opcode() != IrOpcode::kStateValues");
                    if matches!(accumulator.opcode(), IrOpcodeValue::TypedStateValues) {
                        check_eq_2!(
                            1,
                            StateValuesAccess::new(accumulator).size(),
                            c"1 == StateValuesAccess(accumulator).size()"
                        );
                    }
                } else {
                    check!(matches!(accumulator.opcode(), IrOpcodeValue::TypedStateValues) || matches!(accumulator.opcode(), IrOpcodeValue::StateValues), c"accumulator->opcode() == IrOpcode::kTypedStateValues || accumulator->opcode() == IrOpcode::kStateValues");
                    check_eq_2!(
                        0,
                        StateValuesAccess::new(accumulator).size(),
                        c"0 == StateValuesAccess(accumulator).size()"
                    );
                }
            }
            IrOpcodeValue::ObjectId => {
                self.check_type_is(node, Type::object());
            }
            IrOpcodeValue::StateValues
            | IrOpcodeValue::TypedStateValues
            | IrOpcodeValue::ArgumentsElementsState
            | IrOpcodeValue::ArgumentsLengthState
            | IrOpcodeValue::ObjectState
            | IrOpcodeValue::TypedObjectState => {
                // TODO(jarin): what are the constraints on these?
            }
            IrOpcodeValue::Call => {
                // TODO(rossberg): what are the constraints on these?
            }
            IrOpcodeValue::TailCall => {
                // TODO(bmeurer): what are the constraints on these?
            }
            IrOpcodeValue::EnterMachineGraph => {
                self.check_type_is(node, Type::machine());
            }
            IrOpcodeValue::ExitMachineGraph => {
                self.check_value_input_is(node, 0, Type::machine());
            }
            IrOpcodeValue::LoadTrustedPointer => {
                // TODO(manoskouk): what are the constraints here?
            }
            // JavaScript operators
            // --------------------
            IrOpcodeValue::JSEqual
            | IrOpcodeValue::JSStrictEqual
            | IrOpcodeValue::JSLessThan
            | IrOpcodeValue::JSGreaterThan
            | IrOpcodeValue::JSLessThanOrEqual
            | IrOpcodeValue::JSGreaterThanOrEqual => {
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::JSAdd => {
                self.check_type_is(node, Type::numeric_or_string());
            }
            IrOpcodeValue::JSBitwiseOr
            | IrOpcodeValue::JSBitwiseXor
            | IrOpcodeValue::JSBitwiseAnd
            | IrOpcodeValue::JSShiftLeft
            | IrOpcodeValue::JSShiftRight
            | IrOpcodeValue::JSShiftRightLogical
            | IrOpcodeValue::JSSubtract
            | IrOpcodeValue::JSMultiply
            | IrOpcodeValue::JSDivide
            | IrOpcodeValue::JSModulus
            | IrOpcodeValue::JSExponentiate
            | IrOpcodeValue::JSBitwiseNot
            | IrOpcodeValue::JSDecrement
            | IrOpcodeValue::JSIncrement
            | IrOpcodeValue::JSNegate => {
                self.check_type_is(node, Type::numeric());
            }
            IrOpcodeValue::ToBoolean => {
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::JSToLength => {
                self.check_type_is(node, Type::range_f64(0.0, MAX_SAFE_INTEGER, self.zone));
            }
            IrOpcodeValue::JSToName => {
                self.check_type_is(node, Type::name());
            }
            IrOpcodeValue::JSToNumber | IrOpcodeValue::JSToNumberConvertBigInt => {
                self.check_type_is(node, Type::number());
            }
            IrOpcodeValue::JSToBigInt | IrOpcodeValue::JSToBigIntConvertNumber => {
                self.check_type_is(node, Type::bigint());
            }
            IrOpcodeValue::JSToNumeric => {
                self.check_type_is(node, Type::numeric());
            }
            IrOpcodeValue::JSToString => {
                self.check_type_is(node, Type::string());
            }
            IrOpcodeValue::JSToObject => {
                self.check_type_is(node, Type::receiver());
            }
            IrOpcodeValue::JSParseInt => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::any());
                self.check_type_is(node, Type::number());
            }
            IrOpcodeValue::JSRegExpTest => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::string());
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::JSCreate => {
                self.check_type_is(node, Type::object());
            }
            IrOpcodeValue::JSCreateArguments => {
                self.check_type_is(node, Type::array_or_other_object());
            }
            IrOpcodeValue::JSCreateArray => {
                self.check_type_is(node, Type::array());
            }
            IrOpcodeValue::JSCreateArrayIterator => {
                self.check_type_is(node, Type::other_object());
            }
            IrOpcodeValue::JSCreateAsyncFunctionObject => {
                self.check_type_is(node, Type::other_object());
            }
            IrOpcodeValue::JSCreateCollectionIterator => {
                self.check_type_is(node, Type::other_object());
            }
            IrOpcodeValue::JSCreateBoundFunction => {
                self.check_type_is(node, Type::bound_function());
            }
            IrOpcodeValue::JSCreateClosure => {
                self.check_type_is(node, Type::function());
            }
            IrOpcodeValue::JSCreateIterResultObject => {
                self.check_type_is(node, Type::other_object());
            }
            IrOpcodeValue::JSCreateStringIterator => {
                self.check_type_is(node, Type::other_object());
            }
            IrOpcodeValue::JSCreateKeyValueArray => {
                self.check_type_is(node, Type::array());
            }
            IrOpcodeValue::JSCreateObject => {
                self.check_type_is(node, Type::other_object());
            }
            IrOpcodeValue::JSCreateStringWrapper => {
                self.check_type_is(node, Type::string_wrapper());
            }
            IrOpcodeValue::JSCreatePromise => {
                self.check_type_is(node, Type::other_object());
            }
            IrOpcodeValue::JSCreateTypedArray => {
                self.check_type_is(node, Type::typed_array());
            }
            IrOpcodeValue::JSCreateLiteralArray => {
                self.check_type_is(node, Type::array());
            }
            IrOpcodeValue::JSCreateEmptyLiteralArray => {
                self.check_type_is(node, Type::array());
            }
            IrOpcodeValue::JSCreateArrayFromIterable => {
                self.check_type_is(node, Type::array());
            }
            IrOpcodeValue::JSCreateLiteralObject
            | IrOpcodeValue::JSCreateEmptyLiteralObject
            | IrOpcodeValue::JSCloneObject
            | IrOpcodeValue::JSCreateLiteralRegExp => {
                self.check_type_is(node, Type::other_object());
            }
            IrOpcodeValue::JSSetPrototypeProperties => {
                self.check_not_typed(node);
            }
            IrOpcodeValue::JSGetTemplateObject => {
                self.check_type_is(node, Type::array());
            }
            IrOpcodeValue::JSLoadProperty => {
                self.check_type_is(node, Type::any());
                check!(
                    property_access_of(node.op()).feedback().is_valid(),
                    c"PropertyAccessOf(node->op()).feedback().IsValid()"
                );
            }
            IrOpcodeValue::JSLoadNamed => {
                self.check_type_is(node, Type::any());
            }
            IrOpcodeValue::JSLoadNamedFromSuper => {
                self.check_type_is(node, Type::any());
            }
            IrOpcodeValue::JSLoadGlobal => {
                self.check_type_is(node, Type::any());
                check!(
                    load_global_parameters_of(node.op()).feedback().is_valid(),
                    c"LoadGlobalParametersOf(node->op()).feedback().IsValid()"
                );
            }
            IrOpcodeValue::JSSetKeyedProperty => {
                self.check_not_typed(node);
                check!(
                    property_access_of(node.op()).feedback().is_valid(),
                    c"PropertyAccessOf(node->op()).feedback().IsValid()"
                );
            }
            IrOpcodeValue::JSDefineKeyedOwnProperty => {
                self.check_not_typed(node);
                check!(
                    property_access_of(node.op()).feedback().is_valid(),
                    c"PropertyAccessOf(node->op()).feedback().IsValid()"
                );
            }
            IrOpcodeValue::JSSetNamedProperty => {
                self.check_not_typed(node);
            }
            IrOpcodeValue::JSStoreGlobal => {
                self.check_not_typed(node);
                check!(
                    store_global_parameters_of(node.op()).feedback().is_valid(),
                    c"StoreGlobalParametersOf(node->op()).feedback().IsValid()"
                );
            }
            IrOpcodeValue::JSDefineNamedOwnProperty => {
                self.check_not_typed(node);
                check!(
                    define_named_own_property_parameters_of(node.op()).feedback().is_valid(),
                    c"DefineNamedOwnPropertyParametersOf(node->op()).feedback().IsValid()"
                );
            }
            IrOpcodeValue::JSGetIterator => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::any());
            }
            IrOpcodeValue::JSDefineKeyedOwnPropertyInLiteral | IrOpcodeValue::JSStoreInArrayLiteral => {
                self.check_not_typed(node);
                check!(
                    feedback_parameter_of(node.op()).feedback().is_valid(),
                    c"FeedbackParameterOf(node->op()).feedback().IsValid()"
                );
            }
            IrOpcodeValue::JSDeleteProperty
            | IrOpcodeValue::JSHasProperty
            | IrOpcodeValue::JSHasInPrototypeChain
            | IrOpcodeValue::JSInstanceOf
            | IrOpcodeValue::JSOrdinaryHasInstance => {
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::TypeOf => {
                self.check_type_is(node, Type::internalized_string());
            }
            IrOpcodeValue::JSGetSuperConstructor => {
                // We don't check the input for Type::Function because this_function can
                // be context-allocated.
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::non_internal());
            }
            IrOpcodeValue::JSFindNonDefaultConstructorOrConstruct => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::any());
            }
            IrOpcodeValue::JSHasContextExtension => {
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::JSLoadContextNoCell | IrOpcodeValue::JSLoadContext => {
                self.check_type_is(node, Type::any());
            }
            IrOpcodeValue::JSStoreContextNoCell | IrOpcodeValue::JSStoreContext => {
                self.check_not_typed(node);
            }
            IrOpcodeValue::JSCreateFunctionContext
            | IrOpcodeValue::JSCreateCatchContext
            | IrOpcodeValue::JSCreateWithContext
            | IrOpcodeValue::JSCreateBlockContext => {
                self.check_type_is(node, Type::other_internal());
            }
            IrOpcodeValue::JSConstructForwardVarargs
            | IrOpcodeValue::JSConstructForwardAllArgs
            | IrOpcodeValue::JSConstruct
            | IrOpcodeValue::JSConstructWithArrayLike
            | IrOpcodeValue::JSConstructWithSpread => {
                self.check_type_is(node, Type::receiver());
            }
            IrOpcodeValue::JSCallForwardVarargs
            | IrOpcodeValue::JSCall
            | IrOpcodeValue::JSCallWithArrayLike
            | IrOpcodeValue::JSCallWithSpread
            | IrOpcodeValue::JSCallRuntime => {
                self.check_type_is(node, Type::any());
            }
            IrOpcodeValue::JSDetachContextCell => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::any());
                self.check_not_typed(node);
            }
            IrOpcodeValue::JSForInEnumerate => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::other_internal());
            }
            IrOpcodeValue::JSForInPrepare => {
                self.check_type_is(node, Type::any());
            }
            IrOpcodeValue::JSForInNext => {
                self.check_type_is(node, Type::union_(Type::name(), Type::undefined(), self.zone));
            }
            IrOpcodeValue::JSForOfNext => {
                self.check_type_is(node, Type::any());
            }
            IrOpcodeValue::JSLoadMessage | IrOpcodeValue::JSStoreMessage => {}
            IrOpcodeValue::JSLoadModule => {
                self.check_type_is(node, Type::any());
            }
            IrOpcodeValue::JSStoreModule => {
                self.check_not_typed(node);
            }
            IrOpcodeValue::JSGetImportMeta => {
                self.check_type_is(node, Type::any());
            }
            IrOpcodeValue::JSGeneratorStore => {
                self.check_not_typed(node);
            }
            IrOpcodeValue::JSCreateGeneratorObject => {
                self.check_type_is(node, Type::other_object());
            }
            IrOpcodeValue::JSGeneratorRestoreContinuation => {
                self.check_type_is(node, Type::signed_small());
            }
            IrOpcodeValue::JSGeneratorRestoreContextNoCell => {
                self.check_type_is(node, Type::any());
            }
            IrOpcodeValue::JSGeneratorRestoreRegister => {
                self.check_type_is(node, Type::any());
            }
            IrOpcodeValue::JSGeneratorRestoreInputOrDebugPos => {
                self.check_type_is(node, Type::any());
            }
            IrOpcodeValue::JSStackCheck | IrOpcodeValue::JSDebugger => {
                self.check_not_typed(node);
            }
            IrOpcodeValue::JSAsyncFunctionAwait => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::any());
                self.check_type_is(node, Type::other_object());
            }
            IrOpcodeValue::JSAsyncFunctionEnter => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::any());
                self.check_type_is(node, Type::other_object());
            }
            IrOpcodeValue::JSAsyncFunctionReject => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::any());
                self.check_type_is(node, Type::other_object());
            }
            IrOpcodeValue::JSAsyncFunctionResolve => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::any());
                self.check_type_is(node, Type::other_object());
            }
            IrOpcodeValue::JSFulfillPromise => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::any());
                self.check_type_is(node, Type::undefined());
            }
            IrOpcodeValue::JSPerformPromiseThen => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::any());
                self.check_value_input_is(node, 2, Type::any());
                self.check_value_input_is(node, 3, Type::any());
                self.check_type_is(node, Type::receiver());
            }
            IrOpcodeValue::JSPromiseResolve => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::any());
                self.check_type_is(node, Type::receiver());
            }
            IrOpcodeValue::JSRejectPromise => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::any());
                self.check_value_input_is(node, 2, Type::any());
                self.check_type_is(node, Type::undefined());
            }
            IrOpcodeValue::JSResolvePromise => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::any());
                self.check_type_is(node, Type::undefined());
            }
            IrOpcodeValue::JSObjectIsArray => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::Comment
            | IrOpcodeValue::AbortCSADcheck
            | IrOpcodeValue::DebugBreak
            | IrOpcodeValue::Retain
            | IrOpcodeValue::RuntimeAbort => {
                self.check_not_typed(node);
            }
            // Simplified operators
            // -------------------------------
            IrOpcodeValue::BooleanNot => {
                self.check_value_input_is(node, 0, Type::boolean());
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::NumberEqual => {
                self.check_value_input_is(node, 0, Type::number());
                self.check_value_input_is(node, 1, Type::number());
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::NumberLessThan | IrOpcodeValue::NumberLessThanOrEqual => {
                self.check_value_input_is(node, 0, Type::number());
                self.check_value_input_is(node, 1, Type::number());
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd
            | IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract
            | IrOpcodeValue::SpeculativeSmallIntegerAdd
            | IrOpcodeValue::SpeculativeSmallIntegerSubtract
            | IrOpcodeValue::SpeculativeNumberAdd
            | IrOpcodeValue::SpeculativeNumberSubtract
            | IrOpcodeValue::SpeculativeNumberMultiply
            | IrOpcodeValue::SpeculativeNumberPow
            | IrOpcodeValue::SpeculativeNumberDivide
            | IrOpcodeValue::SpeculativeNumberModulus => {
                self.check_type_is(node, Type::number());
            }
            IrOpcodeValue::SpeculativeNumberEqual
            | IrOpcodeValue::SpeculativeNumberLessThan
            | IrOpcodeValue::SpeculativeNumberLessThanOrEqual => {
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::SpeculativeBigIntAdd
            | IrOpcodeValue::SpeculativeBigIntSubtract
            | IrOpcodeValue::SpeculativeBigIntMultiply
            | IrOpcodeValue::SpeculativeBigIntDivide
            | IrOpcodeValue::SpeculativeBigIntModulus
            | IrOpcodeValue::SpeculativeBigIntBitwiseAnd
            | IrOpcodeValue::SpeculativeBigIntBitwiseOr
            | IrOpcodeValue::SpeculativeBigIntBitwiseXor
            | IrOpcodeValue::SpeculativeBigIntShiftLeft
            | IrOpcodeValue::SpeculativeBigIntShiftRight => {
                self.check_type_is(node, Type::bigint());
            }
            IrOpcodeValue::SpeculativeBigIntEqual
            | IrOpcodeValue::SpeculativeBigIntLessThan
            | IrOpcodeValue::SpeculativeBigIntLessThanOrEqual => {
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::SpeculativeBigIntNegate => {
                self.check_type_is(node, Type::bigint());
            }
            IrOpcodeValue::SpeculativeBigIntAsIntN | IrOpcodeValue::SpeculativeBigIntAsUintN => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::bigint());
            }
            IrOpcodeValue::BigIntAdd
            | IrOpcodeValue::BigIntSubtract
            | IrOpcodeValue::BigIntMultiply
            | IrOpcodeValue::BigIntDivide
            | IrOpcodeValue::BigIntModulus
            | IrOpcodeValue::BigIntBitwiseAnd
            | IrOpcodeValue::BigIntBitwiseOr
            | IrOpcodeValue::BigIntBitwiseXor
            | IrOpcodeValue::BigIntShiftLeft
            | IrOpcodeValue::BigIntShiftRight => {
                self.check_value_input_is(node, 0, Type::bigint());
                self.check_value_input_is(node, 1, Type::bigint());
                self.check_type_is(node, Type::bigint());
            }
            IrOpcodeValue::BigIntEqual | IrOpcodeValue::BigIntLessThan | IrOpcodeValue::BigIntLessThanOrEqual => {
                self.check_value_input_is(node, 0, Type::bigint());
                self.check_value_input_is(node, 1, Type::bigint());
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::BigIntNegate => {
                self.check_value_input_is(node, 0, Type::bigint());
                self.check_type_is(node, Type::bigint());
            }
            IrOpcodeValue::SpeculativeToBigInt => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::bigint());
            }
            IrOpcodeValue::NumberAdd
            | IrOpcodeValue::NumberSubtract
            | IrOpcodeValue::NumberMultiply
            | IrOpcodeValue::NumberDivide => {
                self.check_value_input_is(node, 0, Type::number());
                self.check_value_input_is(node, 1, Type::number());
                self.check_type_is(node, Type::number());
            }
            IrOpcodeValue::NumberModulus => {
                self.check_value_input_is(node, 0, Type::number());
                self.check_value_input_is(node, 1, Type::number());
                self.check_type_is(node, Type::number());
            }
            IrOpcodeValue::NumberBitwiseOr | IrOpcodeValue::NumberBitwiseXor | IrOpcodeValue::NumberBitwiseAnd => {
                self.check_value_input_is(node, 0, Type::signed32());
                self.check_value_input_is(node, 1, Type::signed32());
                self.check_type_is(node, Type::signed32());
            }
            IrOpcodeValue::SpeculativeNumberBitwiseOr
            | IrOpcodeValue::SpeculativeNumberBitwiseXor
            | IrOpcodeValue::SpeculativeNumberBitwiseAnd => {
                self.check_type_is(node, Type::signed32());
            }
            IrOpcodeValue::NumberShiftLeft | IrOpcodeValue::NumberShiftRight => {
                self.check_value_input_is(node, 0, Type::signed32());
                self.check_value_input_is(node, 1, Type::unsigned32());
                self.check_type_is(node, Type::signed32());
            }
            IrOpcodeValue::SpeculativeNumberShiftLeft | IrOpcodeValue::SpeculativeNumberShiftRight => {
                self.check_type_is(node, Type::signed32());
            }
            IrOpcodeValue::NumberShiftRightLogical => {
                self.check_value_input_is(node, 0, Type::unsigned32());
                self.check_value_input_is(node, 1, Type::unsigned32());
                self.check_type_is(node, Type::unsigned32());
            }
            IrOpcodeValue::SpeculativeNumberShiftRightLogical => {
                self.check_type_is(node, Type::unsigned32());
            }
            IrOpcodeValue::NumberImul => {
                self.check_value_input_is(node, 0, Type::unsigned32());
                self.check_value_input_is(node, 1, Type::unsigned32());
                self.check_type_is(node, Type::signed32());
            }
            IrOpcodeValue::NumberClz32 => {
                self.check_value_input_is(node, 0, Type::unsigned32());
                self.check_type_is(node, Type::unsigned32());
            }
            IrOpcodeValue::NumberAtan2
            | IrOpcodeValue::NumberMax
            | IrOpcodeValue::NumberMin
            | IrOpcodeValue::NumberPow => {
                self.check_value_input_is(node, 0, Type::number());
                self.check_value_input_is(node, 1, Type::number());
                self.check_type_is(node, Type::number());
            }
            IrOpcodeValue::NumberAbs
            | IrOpcodeValue::NumberCeil
            | IrOpcodeValue::NumberFloor
            | IrOpcodeValue::NumberFround
            | IrOpcodeValue::NumberAcos
            | IrOpcodeValue::NumberAcosh
            | IrOpcodeValue::NumberAsin
            | IrOpcodeValue::NumberAsinh
            | IrOpcodeValue::NumberAtan
            | IrOpcodeValue::NumberAtanh
            | IrOpcodeValue::NumberCos
            | IrOpcodeValue::NumberCosh
            | IrOpcodeValue::NumberExp
            | IrOpcodeValue::NumberExpm1
            | IrOpcodeValue::NumberLog
            | IrOpcodeValue::NumberLog1p
            | IrOpcodeValue::NumberLog2
            | IrOpcodeValue::NumberLog10
            | IrOpcodeValue::NumberCbrt
            | IrOpcodeValue::NumberRound
            | IrOpcodeValue::NumberSign
            | IrOpcodeValue::NumberSin
            | IrOpcodeValue::NumberSinh
            | IrOpcodeValue::NumberSqrt
            | IrOpcodeValue::NumberTan
            | IrOpcodeValue::NumberTanh
            | IrOpcodeValue::NumberTrunc => {
                self.check_value_input_is(node, 0, Type::number());
                self.check_type_is(node, Type::number());
            }
            IrOpcodeValue::NumberToBoolean => {
                self.check_value_input_is(node, 0, Type::number());
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::NumberToInt32 => {
                self.check_value_input_is(node, 0, Type::number());
                self.check_type_is(node, Type::signed32());
            }
            IrOpcodeValue::NumberToString => {
                self.check_value_input_is(node, 0, Type::number());
                self.check_type_is(node, Type::string());
            }
            IrOpcodeValue::NumberToUint32 | IrOpcodeValue::NumberToUint8Clamped => {
                self.check_value_input_is(node, 0, Type::number());
                self.check_type_is(node, Type::unsigned32());
            }
            IrOpcodeValue::Integral32OrMinusZeroToBigInt => {
                self.check_value_input_is(node, 0, Type::integral32_or_minus_zero());
                self.check_type_is(node, Type::bigint());
            }
            IrOpcodeValue::Unsigned32Divide => {
                self.check_value_input_is(node, 0, Type::unsigned32());
                self.check_value_input_is(node, 1, Type::unsigned32());
                self.check_type_is(node, Type::unsigned32());
            }
            IrOpcodeValue::SpeculativeToNumber => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::number());
            }
            IrOpcodeValue::PlainPrimitiveToNumber => {
                self.check_value_input_is(node, 0, Type::plain_primitive());
                self.check_type_is(node, Type::number());
            }
            IrOpcodeValue::PlainPrimitiveToWord32 => {
                self.check_value_input_is(node, 0, Type::plain_primitive());
                self.check_type_is(node, Type::integral32());
            }
            IrOpcodeValue::PlainPrimitiveToFloat64 => {
                self.check_value_input_is(node, 0, Type::plain_primitive());
                self.check_type_is(node, Type::number());
            }
            IrOpcodeValue::StringConcat => {
                self.check_value_input_is(node, 0, TypeCache::get().string_length_type);
                self.check_value_input_is(node, 1, Type::string());
                self.check_value_input_is(node, 2, Type::string());
                self.check_type_is(node, Type::string());
            }
            IrOpcodeValue::StringEqual | IrOpcodeValue::StringLessThan | IrOpcodeValue::StringLessThanOrEqual => {
                self.check_value_input_is(node, 0, Type::string());
                self.check_value_input_is(node, 1, Type::string());
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::StringOrOddballStrictEqual => {
                self.check_value_input_is(node, 0, Type::string_or_oddball());
                self.check_value_input_is(node, 1, Type::string_or_oddball());
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::StringToNumber => {
                self.check_value_input_is(node, 0, Type::string());
                self.check_type_is(node, Type::number());
            }
            IrOpcodeValue::StringCharCodeAt => {
                self.check_value_input_is(node, 0, Type::string());
                self.check_value_input_is(node, 1, Type::unsigned32());
                self.check_type_is(node, Type::unsigned_small());
            }
            IrOpcodeValue::StringCodePointAt => {
                self.check_value_input_is(node, 0, Type::string());
                self.check_value_input_is(node, 1, Type::unsigned32());
                self.check_type_is(node, Type::unsigned_small());
            }
            IrOpcodeValue::StringFromSingleCharCode => {
                self.check_value_input_is(node, 0, Type::number());
                self.check_type_is(node, Type::string());
            }
            IrOpcodeValue::StringFromSingleCodePoint => {
                self.check_value_input_is(node, 0, Type::number());
                self.check_type_is(node, Type::string());
            }
            IrOpcodeValue::StringFromCodePointAt => {
                self.check_value_input_is(node, 0, Type::string());
                self.check_value_input_is(node, 1, Type::unsigned32());
                self.check_type_is(node, Type::string());
            }
            IrOpcodeValue::StringIndexOf => {
                self.check_value_input_is(node, 0, Type::string());
                self.check_value_input_is(node, 1, Type::string());
                self.check_value_input_is(node, 2, Type::signed_small());
                self.check_type_is(node, Type::signed_small());
            }
            IrOpcodeValue::StringLength => {
                self.check_value_input_is(node, 0, Type::string());
                self.check_type_is(node, TypeCache::get().string_length_type);
            }
            IrOpcodeValue::StringWrapperLength => {
                self.check_value_input_is(node, 0, Type::string_wrapper());
                self.check_type_is(node, TypeCache::get().string_length_type);
            }
            IrOpcodeValue::TypedArrayLength => {
                self.check_value_input_is(node, 0, Type::typed_array());
                self.check_type_is(node, TypeCache::get().js_typed_array_length_type);
            }
            IrOpcodeValue::StringToLowerCaseIntl | IrOpcodeValue::StringToUpperCaseIntl => {
                self.check_value_input_is(node, 0, Type::string());
                self.check_type_is(node, Type::string());
            }
            IrOpcodeValue::StringLocaleCompareIntl => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::any());
                self.check_value_input_is(node, 2, Type::any());
                self.check_value_input_is(node, 3, Type::any());
                self.check_type_is(node, Type::number());
            }
            IrOpcodeValue::StringSubstring => {
                self.check_value_input_is(node, 0, Type::string());
                self.check_value_input_is(node, 1, Type::signed_small());
                self.check_value_input_is(node, 2, Type::signed_small());
                self.check_type_is(node, Type::string());
            }
            IrOpcodeValue::ReferenceEqual => {
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::SameValue | IrOpcodeValue::SameValueNumbersOnly => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::any());
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::NumberSameValue => {
                self.check_value_input_is(node, 0, Type::number());
                self.check_value_input_is(node, 1, Type::number());
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::ObjectIsArrayBufferView
            | IrOpcodeValue::ObjectIsBigInt
            | IrOpcodeValue::ObjectIsCallable
            | IrOpcodeValue::ObjectIsConstructor
            | IrOpcodeValue::ObjectIsDetectableCallable
            | IrOpcodeValue::ObjectIsMinusZero
            | IrOpcodeValue::ObjectIsNaN
            | IrOpcodeValue::ObjectIsNonCallable
            | IrOpcodeValue::ObjectIsNumber
            | IrOpcodeValue::ObjectIsReceiver
            | IrOpcodeValue::ObjectIsSmi
            | IrOpcodeValue::ObjectIsString
            | IrOpcodeValue::ObjectIsSymbol
            | IrOpcodeValue::ObjectIsUndetectable => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::NumberIsFloat64Hole => {
                self.check_value_input_is(node, 0, Type::number_or_undefined_or_hole());
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::NumberIsFinite | IrOpcodeValue::NumberIsMinusZero | IrOpcodeValue::NumberIsNaN => {
                self.check_value_input_is(node, 0, Type::number());
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::ObjectIsFiniteNumber => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::NumberIsInteger => {
                self.check_value_input_is(node, 0, Type::number());
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::ObjectIsSafeInteger => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::NumberIsSafeInteger => {
                self.check_value_input_is(node, 0, Type::number());
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::ObjectIsInteger => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::FindOrderedHashMapEntry => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::signed_small());
            }
            IrOpcodeValue::FindOrderedHashMapEntryForInt32Key => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::signed32());
                self.check_type_is(node, Type::signed_small());
            }
            IrOpcodeValue::FindOrderedHashSetEntry => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::signed_small());
            }
            IrOpcodeValue::WeakCollectionGet => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::any());
                self.check_type_is(node, Type::any());
            }
            IrOpcodeValue::ArgumentsLength | IrOpcodeValue::RestLength => {
                self.check_type_is(node, TypeCache::get().arguments_length_type);
            }
            IrOpcodeValue::NewDoubleElements | IrOpcodeValue::NewSmiOrObjectElements => {
                self.check_value_input_is(node, 0, Type::range_f64(0.0, FixedArray::MAX_LENGTH as f64, self.zone));
                self.check_type_is(node, Type::other_internal());
            }
            IrOpcodeValue::NewArgumentsElements => {
                self.check_value_input_is(node, 0, Type::range_f64(0.0, FixedArray::MAX_LENGTH as f64, self.zone));
                self.check_type_is(node, Type::other_internal());
            }
            IrOpcodeValue::NewConsString => {
                self.check_value_input_is(node, 0, TypeCache::get().string_length_type);
                self.check_value_input_is(node, 1, Type::string());
                self.check_value_input_is(node, 2, Type::string());
                self.check_type_is(node, Type::string());
            }
            IrOpcodeValue::Allocate => {
                self.check_value_input_is(node, 0, Type::plain_number());
            }
            IrOpcodeValue::AllocateRaw => {
                // check_value_input_is(node, 0, Type::plain_number());
            }
            IrOpcodeValue::EnsureWritableFastElements => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::internal());
                self.check_type_is(node, Type::internal());
            }
            IrOpcodeValue::MaybeGrowFastElements => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::internal());
                self.check_value_input_is(node, 2, Type::unsigned31());
                self.check_value_input_is(node, 3, Type::unsigned31());
                self.check_type_is(node, Type::internal());
            }
            IrOpcodeValue::TransitionElementsKind => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_not_typed(node);
            }
            IrOpcodeValue::TransitionElementsKindOrCheckMap => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_not_typed(node);
            }
            IrOpcodeValue::ChangeTaggedSignedToInt32 => {
                // Signed32 /\ Tagged -> Signed32 /\ UntaggedInt32
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from = Type::intersect(Type::signed32(), Type::Tagged());
                // Type to = Type::intersect(Type::signed32(), Type::UntaggedInt32());
                // check_value_input_is(node, 0, from));
                // check_type_is(node, to));
            }
            IrOpcodeValue::ChangeTaggedSignedToInt64 => {}
            IrOpcodeValue::ChangeTaggedToInt32 => {
                // Signed32 /\ Tagged -> Signed32 /\ UntaggedInt32
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from = Type::intersect(Type::signed32(), Type::Tagged());
                // Type to = Type::intersect(Type::signed32(), Type::UntaggedInt32());
                // check_value_input_is(node, 0, from));
                // check_type_is(node, to));
            }
            IrOpcodeValue::ChangeTaggedToInt64 => {}
            IrOpcodeValue::ChangeTaggedToUint32 => {
                // Unsigned32 /\ Tagged -> Unsigned32 /\ UntaggedInt32
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from = Type::intersect(Type::unsigned32(), Type::Tagged());
                // Type to =Type::intersect(Type::unsigned32(), Type::UntaggedInt32());
                // check_value_input_is(node, 0, from));
                // check_type_is(node, to));
            }
            IrOpcodeValue::ChangeTaggedToFloat64 => {
                // number_or_undefined /\ Tagged -> Number /\ UntaggedFloat64
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from = Type::intersect(Type::Number(), Type::Tagged());
                // Type to = Type::intersect(Type::Number(), Type::UntaggedFloat64());
                // check_value_input_is(node, 0, from));
                // check_type_is(node, to));
            }
            IrOpcodeValue::ChangeSmiOrHoleToFloat64 | IrOpcodeValue::ChangeNumberOrHoleToFloat64 => {
                // number_or_hole /\ Tagged -> Number /\ UntaggedFloat64
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from = Type::intersect(Type::number_or_hole(), Type::Tagged());
                // Type to = Type::intersect(Type::Number(), Type::UntaggedFloat64());
                // check_value_input_is(node, 0, from));
                // check_type_is(node, to));
            }
            IrOpcodeValue::ChangeTaggedToTaggedSigned | IrOpcodeValue::ChangeTaggedToTaggedPointer => {}
            IrOpcodeValue::TruncateTaggedToFloat64PreserveUndefined | IrOpcodeValue::TruncateTaggedToFloat64 => {
                // number_or_undefined /\ Tagged -> Number /\ UntaggedFloat64
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from = Type::intersect(Type::number_or_undefined(),
                // Type::Tagged());
                // Type to = Type::intersect(Type::Number(), Type::UntaggedFloat64());
                // check_value_input_is(node, 0, from));
                // check_type_is(node, to));
            }
            IrOpcodeValue::ChangeInt31ToTaggedSigned => {
                // Signed31 /\ UntaggedInt32 -> Signed31 /\ Tagged
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from =Type::intersect(Type::signed31(), Type::UntaggedInt32());
                // Type to = Type::intersect(Type::signed31(), Type::Tagged());
                // check_value_input_is(node, 0, from));
                // check_type_is(node, to));
            }
            IrOpcodeValue::ChangeInt32ToTagged => {
                // Signed32 /\ UntaggedInt32 -> Signed32 /\ Tagged
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from =Type::intersect(Type::signed32(), Type::UntaggedInt32());
                // Type to = Type::intersect(Type::signed32(), Type::Tagged());
                // check_value_input_is(node, 0, from));
                // check_type_is(node, to));
            }
            IrOpcodeValue::ChangeInt64ToTagged => {}
            IrOpcodeValue::ChangeUint32ToTagged => {
                // Unsigned32 /\ UntaggedInt32 -> Unsigned32 /\ Tagged
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from=Type::intersect(Type::unsigned32(),Type::UntaggedInt32());
                // Type to = Type::intersect(Type::unsigned32(), Type::Tagged());
                // check_value_input_is(node, 0, from));
                // check_type_is(node, to));
            }
            IrOpcodeValue::ChangeUint64ToTagged => {}
            IrOpcodeValue::ChangeFloat64ToTagged => {
                // Number /\ UntaggedFloat64 -> Number /\ Tagged
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from =Type::intersect(Type::Number(), Type::UntaggedFloat64());
                // Type to = Type::intersect(Type::Number(), Type::Tagged());
                // check_value_input_is(node, 0, from));
                // check_type_is(node, to));
            }
            IrOpcodeValue::ChangeFloat64ToTaggedPointer => {}
            IrOpcodeValue::ChangeFloat64OrUndefinedToTagged => {}
            IrOpcodeValue::ChangeTaggedToBit => {
                // Boolean /\ TaggedPtr -> Boolean /\ UntaggedInt1
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from = Type::intersect(Type::Boolean(), Type::TaggedPtr());
                // Type to = Type::intersect(Type::Boolean(), Type::UntaggedInt1());
                // check_value_input_is(node, 0, from));
                // check_type_is(node, to));
            }
            IrOpcodeValue::ChangeBitToTagged => {
                // Boolean /\ UntaggedInt1 -> Boolean /\ TaggedPtr
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from = Type::intersect(Type::Boolean(), Type::UntaggedInt1());
                // Type to = Type::intersect(Type::Boolean(), Type::TaggedPtr());
                // check_value_input_is(node, 0, from));
                // check_type_is(node, to));
            }
            IrOpcodeValue::TruncateNumberOrOddballToWord32 => {
                // Number /\ Tagged -> Signed32 /\ UntaggedInt32
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from = Type::intersect(Type::Number(), Type::Tagged());
                // Type to = Type::intersect(Type::Number(), Type::UntaggedInt32());
                // check_value_input_is(node, 0, from));
                // check_type_is(node, to));
            }
            IrOpcodeValue::TruncateSmiOrHoleToWord32 | IrOpcodeValue::TruncateNumberOrOddballOrHoleToWord32 => {
                // Number /\ Tagged -> Signed32 /\ UntaggedInt32
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from = Type::intersect(Type::Number(), Type::Tagged());
                // Type to = Type::intersect(Type::Number(), Type::UntaggedInt32());
                // check_value_input_is(node, 0, from));
                // check_type_is(node, to));
            }
            IrOpcodeValue::TruncateBigIntToWord64 => {
                self.check_value_input_is(node, 0, Type::bigint());
                self.check_type_is(node, Type::bigint());
            }
            IrOpcodeValue::ChangeInt64ToBigInt => {
                self.check_value_input_is(node, 0, Type::signed_bigint64());
                self.check_type_is(node, Type::signed_bigint64());
            }
            IrOpcodeValue::ChangeUint64ToBigInt => {
                self.check_value_input_is(node, 0, Type::unsigned_bigint64());
                self.check_type_is(node, Type::unsigned_bigint64());
            }
            IrOpcodeValue::TruncateTaggedToBit | IrOpcodeValue::TruncateTaggedPointerToBit => {}
            IrOpcodeValue::CheckBounds => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, TypeCache::get().positive_safe_integer);
                self.check_type_is(node, TypeCache::get().positive_safe_integer);
            }
            IrOpcodeValue::CheckClosure => {
                // Any -> Function
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::function());
            }
            IrOpcodeValue::CheckHeapObject => {
                self.check_value_input_is(node, 0, Type::any());
            }
            IrOpcodeValue::CheckIf => {
                self.check_value_input_is(node, 0, Type::boolean());
                self.check_not_typed(node);
            }
            IrOpcodeValue::CheckInternalizedString => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::internalized_string());
            }
            IrOpcodeValue::CheckMaps => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_not_typed(node);
            }
            IrOpcodeValue::CheckHomomorphic => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_not_typed(node);
            }
            IrOpcodeValue::CompareMaps => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::boolean());
            }
            IrOpcodeValue::CheckNumber => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::number());
            }
            IrOpcodeValue::CheckNumberOrUndefined => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::number_or_undefined());
            }
            IrOpcodeValue::CheckNumberFitsInt32 => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::signed32());
            }
            IrOpcodeValue::CheckReceiver => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::receiver());
            }
            IrOpcodeValue::CheckReceiverOrNullOrUndefined => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::receiver_or_null_or_undefined());
            }
            IrOpcodeValue::CheckSmi => {
                self.check_value_input_is(node, 0, Type::any());
            }
            IrOpcodeValue::CheckString => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::string());
            }
            IrOpcodeValue::CheckStringOrStringWrapper => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::string_or_string_wrapper());
            }
            IrOpcodeValue::CheckStringOrOddball => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::string_or_oddball());
            }
            IrOpcodeValue::CheckSymbol => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::symbol());
            }
            IrOpcodeValue::ConvertReceiver => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::any());
                self.check_value_input_is(node, 2, Type::any());
                self.check_type_is(node, Type::receiver());
            }
            IrOpcodeValue::CheckedInt32Add
            | IrOpcodeValue::CheckedInt32Sub
            | IrOpcodeValue::CheckedInt32Div
            | IrOpcodeValue::CheckedInt32Mod
            | IrOpcodeValue::CheckedUint32Div
            | IrOpcodeValue::CheckedUint32Mod
            | IrOpcodeValue::CheckedInt32Mul
            | IrOpcodeValue::CheckedInt32ToTaggedSigned
            | IrOpcodeValue::CheckedInt64ToInt32
            | IrOpcodeValue::CheckedInt64ToAdditiveSafeInteger
            | IrOpcodeValue::CheckedInt64ToTaggedSigned
            | IrOpcodeValue::CheckedUint32Bounds
            | IrOpcodeValue::CheckedUint32ToInt32
            | IrOpcodeValue::CheckedUint32ToTaggedSigned
            | IrOpcodeValue::CheckedUint64Bounds
            | IrOpcodeValue::CheckedUint64ToInt32
            | IrOpcodeValue::CheckedUint64ToInt64
            | IrOpcodeValue::CheckedUint64ToTaggedSigned
            | IrOpcodeValue::CheckedFloat64ToInt32
            | IrOpcodeValue::CheckedFloat64ToAdditiveSafeInteger
            | IrOpcodeValue::CheckedFloat64ToInt64
            | IrOpcodeValue::CheckedInt32ToUint64
            | IrOpcodeValue::CheckedInt64ToUint64
            | IrOpcodeValue::CheckedFloat64ToUint64
            | IrOpcodeValue::CheckedTaggedSignedToInt32
            | IrOpcodeValue::CheckedTaggedToInt32
            | IrOpcodeValue::CheckedTaggedToArrayIndex
            | IrOpcodeValue::CheckedTaggedToAdditiveSafeInteger
            | IrOpcodeValue::CheckedTaggedToInt64
            | IrOpcodeValue::CheckedTaggedToUint64
            | IrOpcodeValue::CheckedTaggedToFloat64
            | IrOpcodeValue::CheckedTaggedToTaggedSigned
            | IrOpcodeValue::CheckedTaggedToTaggedPointer
            | IrOpcodeValue::CheckedTruncateTaggedToWord32
            | IrOpcodeValue::CheckedAdditiveSafeIntegerAdd
            | IrOpcodeValue::CheckedAdditiveSafeIntegerSub
            | IrOpcodeValue::CheckedInt64Add
            | IrOpcodeValue::CheckedInt64Sub
            | IrOpcodeValue::CheckedInt64Mul
            | IrOpcodeValue::CheckedInt64Div
            | IrOpcodeValue::CheckedInt64Mod
            | IrOpcodeValue::AssertType
            | IrOpcodeValue::VerifyType
            | IrOpcodeValue::CheckTurboshaftTypeOf => {}
            IrOpcodeValue::DoubleArrayMin | IrOpcodeValue::DoubleArrayMax => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::number());
            }
            IrOpcodeValue::CheckFloat64Hole => {
                self.check_value_input_is(node, 0, Type::number_or_undefined_or_hole());
                self.check_type_is(node, Type::number_or_undefined());
            }
            IrOpcodeValue::ChangeFloat64HoleToTagged => {
                self.check_value_input_is(node, 0, Type::number_or_hole());
                self.check_type_is(node, Type::number_or_undefined());
            }
            IrOpcodeValue::ChangeFloat64OrUndefinedOrHoleToTagged => {
                self.check_value_input_is(node, 0, Type::number_or_undefined_or_hole());
                self.check_type_is(node, Type::number_or_undefined_or_hole());
            }
            IrOpcodeValue::CheckNotTaggedHole => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::non_internal());
            }
            IrOpcodeValue::ConvertTaggedHoleToUndefined => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::non_internal());
            }
            IrOpcodeValue::CheckEqualsInternalizedString => {
                self.check_value_input_is(node, 0, Type::internalized_string());
                self.check_value_input_is(node, 1, Type::any());
                self.check_not_typed(node);
            }
            IrOpcodeValue::CheckEqualsSymbol => {
                self.check_value_input_is(node, 0, Type::symbol());
                self.check_value_input_is(node, 1, Type::any());
                self.check_not_typed(node);
            }
            IrOpcodeValue::LoadFieldByIndex => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::signed_small());
                self.check_type_is(node, Type::non_internal());
            }
            IrOpcodeValue::LoadDictionaryField => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_value_input_is(node, 1, Type::any());
                self.check_value_input_is(node, 2, Type::any());
                self.check_value_input_is(node, 3, Type::any());
                self.check_type_is(node, Type::non_internal());
            }
            IrOpcodeValue::LoadField | IrOpcodeValue::LoadMessage => {
                // Object -> fieldtype
                // TODO(rossberg): activate once machine ops are typed.
                // check_value_input_is(node, 0, Type::Object());
                // check_type_is(node, field_access_of(node->op()).type);
            }
            IrOpcodeValue::LoadElement | IrOpcodeValue::LoadStackArgument => {
                // Object -> elementtype
                // TODO(rossberg): activate once machine ops are typed.
                // check_value_input_is(node, 0, Type::Object());
                // check_type_is(node, element_access_of(node->op()).type));
            }
            IrOpcodeValue::LoadFromObject | IrOpcodeValue::LoadImmutableFromObject => {
                self.check_value_input_is(node, 0, Type::receiver());
            }
            IrOpcodeValue::LoadTypedElement => {}
            IrOpcodeValue::LoadDataViewElement => {}
            IrOpcodeValue::StoreField | IrOpcodeValue::StoreMessage => {
                // (Object, fieldtype) -> _|_
                // TODO(rossberg): activate once machine ops are typed.
                // check_value_input_is(node, 0, Type::Object());
                // check_value_input_is(node, 1, field_access_of(node->op()).type));
                self.check_not_typed(node);
            }
            IrOpcodeValue::StoreElement => {
                // (Object, elementtype) -> _|_
                // TODO(rossberg): activate once machine ops are typed.
                // check_value_input_is(node, 0, Type::Object());
                // check_value_input_is(node, 1, element_access_of(node->op()).type));
                self.check_not_typed(node);
            }
            IrOpcodeValue::StoreToObject | IrOpcodeValue::InitializeImmutableInObject => {
                // TODO(gsps): Can we check some types here?
            }
            IrOpcodeValue::TransitionAndStoreElement => {
                self.check_not_typed(node);
            }
            IrOpcodeValue::TransitionAndStoreNumberElement => {
                self.check_not_typed(node);
            }
            IrOpcodeValue::TransitionAndStoreNonNumberElement => {
                self.check_not_typed(node);
            }
            IrOpcodeValue::StoreSignedSmallElement => {
                self.check_not_typed(node);
            }
            IrOpcodeValue::StoreTypedElement => {
                self.check_not_typed(node);
            }
            IrOpcodeValue::StoreDataViewElement => {
                self.check_not_typed(node);
            }
            IrOpcodeValue::NumberSilenceNaN => {
                self.check_value_input_is(node, 0, Type::number_or_undefined());
                self.check_type_is(node, Type::number_or_undefined());
            }
            IrOpcodeValue::MapGuard => {
                self.check_not_typed(node);
            }
            IrOpcodeValue::TypeGuard => {
                self.check_type_is(node, type_guard_type_of(node.op()));
            }
            IrOpcodeValue::DateNow => {
                check_eq!(0, value_count, c"0 == value_count");
                self.check_type_is(node, Type::number());
            }
            IrOpcodeValue::CheckBigInt => {
                self.check_value_input_is(node, 0, Type::any());
                self.check_type_is(node, Type::bigint());
            }
            IrOpcodeValue::CheckedBigIntToBigInt64 => {
                self.check_value_input_is(node, 0, Type::bigint());
                self.check_type_is(node, Type::signed_bigint64());
            }
            IrOpcodeValue::FastApiCall => {
                check_ge!(value_count, 1, c"value_count >= 1");
                self.check_value_input_is(node, 0, Type::any()); // receiver
            }
            IrOpcodeValue::GetContinuationPreservedEmbedderData => {
                check_eq!(value_count, 0, c"value_count == 0");
                check_eq!(effect_count, 1, c"effect_count == 1");
                self.check_type_is(node, Type::any());
            }
            IrOpcodeValue::SetContinuationPreservedEmbedderData => {
                check_eq!(value_count, 1, c"value_count == 1");
                check_eq!(effect_count, 1, c"effect_count == 1");
                self.check_value_input_is(node, 0, Type::any());
                self.check_not_typed(node);
            }
            IrOpcodeValue::SLVerifierHint => {
                // sl_verifier_hint is internal to SimplifiedLowering and should never be
                // seen by the verifier.
                unreachable!();
            }
            IrOpcodeValue::JSWasmCall => {
                check_ge!(value_count, 3, c"value_count >= 3");
                self.check_type_is(node, Type::any());
                self.check_value_input_is(node, 0, Type::any()); // callee
            }
            IrOpcodeValue::WasmTypeCheck
            | IrOpcodeValue::WasmTypeCheckAbstract
            | IrOpcodeValue::WasmTypeCast
            | IrOpcodeValue::WasmTypeCastAbstract
            | IrOpcodeValue::RttCanon
            | IrOpcodeValue::Null
            | IrOpcodeValue::IsNull
            | IrOpcodeValue::IsNotNull
            | IrOpcodeValue::AssertNotNull
            | IrOpcodeValue::WasmAnyConvertExtern
            | IrOpcodeValue::WasmExternConvertAny
            | IrOpcodeValue::WasmStructGet
            | IrOpcodeValue::WasmStructSet
            | IrOpcodeValue::WasmArrayGet
            | IrOpcodeValue::WasmArraySet
            | IrOpcodeValue::WasmArrayLength
            | IrOpcodeValue::WasmArrayInitializeLength
            | IrOpcodeValue::StringAsWtf16
            | IrOpcodeValue::StringPrepareForGetCodeunit
            | IrOpcodeValue::LoadStackPointer
            | IrOpcodeValue::SetStackPointer => {
                // TODO(7748): What are the constraints here?
            }
            // Machine operators
            // -----------------------
            IrOpcodeValue::Load
            | IrOpcodeValue::LoadImmutable
            | IrOpcodeValue::TrappingLoad
            | IrOpcodeValue::TrappingStore
            | IrOpcodeValue::LoadTrapOnNull
            | IrOpcodeValue::StoreTrapOnNull
            | IrOpcodeValue::Store
            | IrOpcodeValue::StorePair
            | IrOpcodeValue::StoreTrustedPointer
            | IrOpcodeValue::StackSlot
            | IrOpcodeValue::Word32And
            | IrOpcodeValue::Word32Or
            | IrOpcodeValue::Word32Xor
            | IrOpcodeValue::Word32Shl
            | IrOpcodeValue::Word32Shr
            | IrOpcodeValue::Word32Sar
            | IrOpcodeValue::Word32Rol
            | IrOpcodeValue::Word32Ror
            | IrOpcodeValue::Word32Equal
            | IrOpcodeValue::Word32Clz
            | IrOpcodeValue::Word32Ctz
            | IrOpcodeValue::Word32ReverseBits
            | IrOpcodeValue::Word32ReverseBytes
            | IrOpcodeValue::Int32AbsWithOverflow
            | IrOpcodeValue::Word32Popcnt
            | IrOpcodeValue::Word64And
            | IrOpcodeValue::Word64Or
            | IrOpcodeValue::Word64Xor
            | IrOpcodeValue::Word64Shl
            | IrOpcodeValue::Word64Shr
            | IrOpcodeValue::Word64Sar
            | IrOpcodeValue::Word64Rol
            | IrOpcodeValue::Word64Ror
            | IrOpcodeValue::Word64Clz
            | IrOpcodeValue::Word64Ctz
            | IrOpcodeValue::Word64RolLowerable
            | IrOpcodeValue::Word64RorLowerable
            | IrOpcodeValue::Word64ClzLowerable
            | IrOpcodeValue::Word64CtzLowerable
            | IrOpcodeValue::Word64Popcnt
            | IrOpcodeValue::Word64ReverseBits
            | IrOpcodeValue::Word64ReverseBytes
            | IrOpcodeValue::Simd128ReverseBytes
            | IrOpcodeValue::Int64AbsWithOverflow
            | IrOpcodeValue::Word64Equal
            | IrOpcodeValue::Int32Add
            | IrOpcodeValue::Int32AddWithOverflow
            | IrOpcodeValue::Int32Sub
            | IrOpcodeValue::Int32SubWithOverflow
            | IrOpcodeValue::Int32Mul
            | IrOpcodeValue::Int32MulWithOverflow
            | IrOpcodeValue::Int32MulHigh
            | IrOpcodeValue::Int32Div
            | IrOpcodeValue::Int32Mod
            | IrOpcodeValue::Int32LessThan
            | IrOpcodeValue::Int32LessThanOrEqual
            | IrOpcodeValue::Uint32Div
            | IrOpcodeValue::Uint32Mod
            | IrOpcodeValue::Uint32MulHigh
            | IrOpcodeValue::Uint32LessThan
            | IrOpcodeValue::Uint32LessThanOrEqual
            | IrOpcodeValue::Int64Add
            | IrOpcodeValue::Int64AddWithOverflow
            | IrOpcodeValue::Int64Sub
            | IrOpcodeValue::Int64SubWithOverflow
            | IrOpcodeValue::Int64Mul
            | IrOpcodeValue::Int64MulHigh
            | IrOpcodeValue::Int64MulWithOverflow
            | IrOpcodeValue::Int64Div
            | IrOpcodeValue::Int64Mod
            | IrOpcodeValue::Int64LessThan
            | IrOpcodeValue::Int64LessThanOrEqual
            | IrOpcodeValue::Uint64Div
            | IrOpcodeValue::Uint64Mod
            | IrOpcodeValue::Uint64MulHigh
            | IrOpcodeValue::Uint64LessThan
            | IrOpcodeValue::Uint64LessThanOrEqual
            | IrOpcodeValue::Float32Add
            | IrOpcodeValue::Float32Sub
            | IrOpcodeValue::Float32Neg
            | IrOpcodeValue::Float32Mul
            | IrOpcodeValue::Float32Div
            | IrOpcodeValue::Float32Abs
            | IrOpcodeValue::Float32Sqrt
            | IrOpcodeValue::Float32Equal
            | IrOpcodeValue::Float32LessThan
            | IrOpcodeValue::Float32LessThanOrEqual
            | IrOpcodeValue::Float32Max
            | IrOpcodeValue::Float32Min
            | IrOpcodeValue::Float64Add
            | IrOpcodeValue::Float64Sub
            | IrOpcodeValue::Float64Neg
            | IrOpcodeValue::Float64Mul
            | IrOpcodeValue::Float64Div
            | IrOpcodeValue::Float64Mod
            | IrOpcodeValue::Float64Max
            | IrOpcodeValue::Float64Min
            | IrOpcodeValue::Float64Abs
            | IrOpcodeValue::Float64Acos
            | IrOpcodeValue::Float64Acosh
            | IrOpcodeValue::Float64Asin
            | IrOpcodeValue::Float64Asinh
            | IrOpcodeValue::Float64Atan
            | IrOpcodeValue::Float64Atan2
            | IrOpcodeValue::Float64Atanh
            | IrOpcodeValue::Float64Cbrt
            | IrOpcodeValue::Float64Cos
            | IrOpcodeValue::Float64Cosh
            | IrOpcodeValue::Float64Exp
            | IrOpcodeValue::Float64Expm1
            | IrOpcodeValue::Float64Log
            | IrOpcodeValue::Float64Log1p
            | IrOpcodeValue::Float64Log10
            | IrOpcodeValue::Float64Log2
            | IrOpcodeValue::Float64Pow
            | IrOpcodeValue::Float64Sin
            | IrOpcodeValue::Float64Sinh
            | IrOpcodeValue::Float64Sqrt
            | IrOpcodeValue::Float64Tan
            | IrOpcodeValue::Float64Tanh
            | IrOpcodeValue::Float32RoundDown
            | IrOpcodeValue::Float64RoundDown
            | IrOpcodeValue::Float32RoundUp
            | IrOpcodeValue::Float64RoundUp
            | IrOpcodeValue::Float32RoundTruncate
            | IrOpcodeValue::Float64RoundTruncate
            | IrOpcodeValue::Float64RoundTiesAway
            | IrOpcodeValue::Float32RoundTiesEven
            | IrOpcodeValue::Float64RoundTiesEven
            | IrOpcodeValue::Float64Equal
            | IrOpcodeValue::Float64LessThan
            | IrOpcodeValue::Float64LessThanOrEqual
            | IrOpcodeValue::TruncateInt64ToInt32
            | IrOpcodeValue::RoundFloat64ToInt32
            | IrOpcodeValue::RoundInt32ToFloat32
            | IrOpcodeValue::RoundInt64ToFloat32
            | IrOpcodeValue::RoundInt64ToFloat64
            | IrOpcodeValue::RoundUint32ToFloat32
            | IrOpcodeValue::RoundUint64ToFloat64
            | IrOpcodeValue::RoundUint64ToFloat32
            | IrOpcodeValue::TruncateFloat64ToFloat32
            | IrOpcodeValue::ChangeFloat16RawBitsToFloat64
            | IrOpcodeValue::TruncateFloat64ToFloat16RawBits
            | IrOpcodeValue::TruncateFloat64ToWord32
            | IrOpcodeValue::BitcastFloat32ToInt32
            | IrOpcodeValue::BitcastFloat64ToInt64
            | IrOpcodeValue::BitcastInt32ToFloat32
            | IrOpcodeValue::BitcastInt64ToFloat64
            | IrOpcodeValue::BitcastTaggedToWord
            | IrOpcodeValue::BitcastTaggedToWordForTagAndSmiBits
            | IrOpcodeValue::BitcastWordToTagged
            | IrOpcodeValue::BitcastWordToTaggedSigned
            | IrOpcodeValue::ChangeInt32ToInt64
            | IrOpcodeValue::ChangeUint32ToUint64
            | IrOpcodeValue::ChangeInt32ToFloat64
            | IrOpcodeValue::ChangeInt64ToFloat64
            | IrOpcodeValue::ChangeUint32ToFloat64
            | IrOpcodeValue::ChangeFloat32ToFloat64
            | IrOpcodeValue::ChangeFloat64ToInt32
            | IrOpcodeValue::ChangeFloat64ToInt64
            | IrOpcodeValue::ChangeFloat64ToUint32
            | IrOpcodeValue::ChangeFloat64ToUint64
            | IrOpcodeValue::Float64SilenceNaN
            | IrOpcodeValue::TruncateFloat64ToInt64
            | IrOpcodeValue::TruncateFloat64ToUint32
            | IrOpcodeValue::TruncateFloat32ToInt32
            | IrOpcodeValue::TruncateFloat32ToUint32
            | IrOpcodeValue::TryTruncateFloat32ToInt64
            | IrOpcodeValue::TryTruncateFloat64ToInt64
            | IrOpcodeValue::TryTruncateFloat32ToUint64
            | IrOpcodeValue::TryTruncateFloat64ToUint64
            | IrOpcodeValue::TryTruncateFloat64ToInt32
            | IrOpcodeValue::TryTruncateFloat64ToUint32
            | IrOpcodeValue::Float64ExtractLowWord32
            | IrOpcodeValue::Float64ExtractHighWord32
            | IrOpcodeValue::Float64InsertLowWord32
            | IrOpcodeValue::Float64InsertHighWord32
            | IrOpcodeValue::Word32Select
            | IrOpcodeValue::Word64Select
            | IrOpcodeValue::Float32Select
            | IrOpcodeValue::Float64Select
            | IrOpcodeValue::Int32PairAdd
            | IrOpcodeValue::Int32PairSub
            | IrOpcodeValue::Int32PairMul
            | IrOpcodeValue::Word32PairShl
            | IrOpcodeValue::Word32PairShr
            | IrOpcodeValue::Word32PairSar
            | IrOpcodeValue::LoadStackCheckOffset
            | IrOpcodeValue::LoadFramePointer
            | IrOpcodeValue::LoadParentFramePointer
            | IrOpcodeValue::LoadRootRegister
            | IrOpcodeValue::UnalignedLoad
            | IrOpcodeValue::UnalignedStore
            | IrOpcodeValue::MemoryBarrier
            | IrOpcodeValue::Word32AtomicLoad
            | IrOpcodeValue::Word32AtomicStore
            | IrOpcodeValue::Word32AtomicExchange
            | IrOpcodeValue::Word32AtomicCompareExchange
            | IrOpcodeValue::Word32AtomicAdd
            | IrOpcodeValue::Word32AtomicSub
            | IrOpcodeValue::Word32AtomicAnd
            | IrOpcodeValue::Word32AtomicOr
            | IrOpcodeValue::Word32AtomicXor
            | IrOpcodeValue::Word64AtomicLoad
            | IrOpcodeValue::Word64AtomicStore
            | IrOpcodeValue::Word64AtomicAdd
            | IrOpcodeValue::Word64AtomicSub
            | IrOpcodeValue::Word64AtomicAnd
            | IrOpcodeValue::Word64AtomicOr
            | IrOpcodeValue::Word64AtomicXor
            | IrOpcodeValue::Word64AtomicExchange
            | IrOpcodeValue::Word64AtomicCompareExchange
            | IrOpcodeValue::Word32AtomicPairLoad
            | IrOpcodeValue::Word32AtomicPairStore
            | IrOpcodeValue::Word32AtomicPairAdd
            | IrOpcodeValue::Word32AtomicPairSub
            | IrOpcodeValue::Word32AtomicPairAnd
            | IrOpcodeValue::Word32AtomicPairOr
            | IrOpcodeValue::Word32AtomicPairXor
            | IrOpcodeValue::Word32AtomicPairExchange
            | IrOpcodeValue::Word32AtomicPairCompareExchange
            | IrOpcodeValue::SignExtendWord8ToInt32
            | IrOpcodeValue::SignExtendWord16ToInt32
            | IrOpcodeValue::SignExtendWord8ToInt64
            | IrOpcodeValue::SignExtendWord16ToInt64
            | IrOpcodeValue::SignExtendWord32ToInt64
            | IrOpcodeValue::MajorGCForCompilerTesting
            | IrOpcodeValue::StaticAssert
            | IrOpcodeValue::StackPointerGreaterThan
            | IrOpcodeValue::TraceInstruction
            | IrOpcodeValue::F64x2Splat
            | IrOpcodeValue::F64x2ExtractLane
            | IrOpcodeValue::F64x2ReplaceLane
            | IrOpcodeValue::F64x2MoveLane
            | IrOpcodeValue::F64x2Abs
            | IrOpcodeValue::F64x2Neg
            | IrOpcodeValue::F64x2Sqrt
            | IrOpcodeValue::F64x2Add
            | IrOpcodeValue::F64x2Sub
            | IrOpcodeValue::F64x2Mul
            | IrOpcodeValue::F64x2Div
            | IrOpcodeValue::F64x2Min
            | IrOpcodeValue::F64x2Max
            | IrOpcodeValue::F64x2Eq
            | IrOpcodeValue::F64x2Ne
            | IrOpcodeValue::F64x2Lt
            | IrOpcodeValue::F64x2Le
            | IrOpcodeValue::F64x2Qfma
            | IrOpcodeValue::F64x2Qfms
            | IrOpcodeValue::F64x2Pmin
            | IrOpcodeValue::F64x2Pmax
            | IrOpcodeValue::F64x2Ceil
            | IrOpcodeValue::F64x2Floor
            | IrOpcodeValue::F64x2Trunc
            | IrOpcodeValue::F64x2NearestInt
            | IrOpcodeValue::F64x2ConvertLowI32x4S
            | IrOpcodeValue::F64x2ConvertLowI32x4U
            | IrOpcodeValue::F64x2PromoteLowF32x4
            | IrOpcodeValue::F32x4Splat
            | IrOpcodeValue::F32x4ExtractLane
            | IrOpcodeValue::F32x4ReplaceLane
            | IrOpcodeValue::F32x4MoveLane
            | IrOpcodeValue::F32x4SConvertI32x4
            | IrOpcodeValue::F32x4UConvertI32x4
            | IrOpcodeValue::F32x4Abs
            | IrOpcodeValue::F32x4Neg
            | IrOpcodeValue::F32x4Sqrt
            | IrOpcodeValue::F32x4Add
            | IrOpcodeValue::F32x4Sub
            | IrOpcodeValue::F32x4Mul
            | IrOpcodeValue::F32x4Div
            | IrOpcodeValue::F32x4Min
            | IrOpcodeValue::F32x4Max
            | IrOpcodeValue::F32x4Eq
            | IrOpcodeValue::F32x4Ne
            | IrOpcodeValue::F32x4Lt
            | IrOpcodeValue::F32x4Le
            | IrOpcodeValue::F32x4Gt
            | IrOpcodeValue::F32x4Ge
            | IrOpcodeValue::F32x4Qfma
            | IrOpcodeValue::F32x4Qfms
            | IrOpcodeValue::F32x4Pmin
            | IrOpcodeValue::F32x4Pmax
            | IrOpcodeValue::F32x4Ceil
            | IrOpcodeValue::F32x4Floor
            | IrOpcodeValue::F32x4Trunc
            | IrOpcodeValue::F32x4NearestInt
            | IrOpcodeValue::F32x4DemoteF64x2Zero
            | IrOpcodeValue::F16x8Splat
            | IrOpcodeValue::F16x8ExtractLane
            | IrOpcodeValue::F16x8ReplaceLane
            | IrOpcodeValue::F16x8MoveLane
            | IrOpcodeValue::F16x8Abs
            | IrOpcodeValue::F16x8Neg
            | IrOpcodeValue::F16x8Sqrt
            | IrOpcodeValue::F16x8Ceil
            | IrOpcodeValue::F16x8Floor
            | IrOpcodeValue::F16x8Trunc
            | IrOpcodeValue::F16x8NearestInt
            | IrOpcodeValue::F16x8Add
            | IrOpcodeValue::F16x8Sub
            | IrOpcodeValue::F16x8Mul
            | IrOpcodeValue::F16x8Div
            | IrOpcodeValue::F16x8Min
            | IrOpcodeValue::F16x8Max
            | IrOpcodeValue::F16x8Pmin
            | IrOpcodeValue::F16x8Pmax
            | IrOpcodeValue::F16x8Eq
            | IrOpcodeValue::F16x8Ne
            | IrOpcodeValue::F16x8Lt
            | IrOpcodeValue::F16x8Le
            | IrOpcodeValue::F16x8Gt
            | IrOpcodeValue::F16x8Ge
            | IrOpcodeValue::I16x8SConvertF16x8
            | IrOpcodeValue::I16x8UConvertF16x8
            | IrOpcodeValue::F16x8SConvertI16x8
            | IrOpcodeValue::F16x8UConvertI16x8
            | IrOpcodeValue::F16x8DemoteF32x4Zero
            | IrOpcodeValue::F16x8DemoteF64x2Zero
            | IrOpcodeValue::F32x4PromoteLowF16x8
            | IrOpcodeValue::F16x8Qfma
            | IrOpcodeValue::F16x8Qfms
            | IrOpcodeValue::I64x2Splat
            | IrOpcodeValue::I64x2SplatI32Pair
            | IrOpcodeValue::I64x2ExtractLane
            | IrOpcodeValue::I64x2ReplaceLane
            | IrOpcodeValue::I64x2MoveLane
            | IrOpcodeValue::I64x2ReplaceLaneI32Pair
            | IrOpcodeValue::I64x2Abs
            | IrOpcodeValue::I64x2Neg
            | IrOpcodeValue::I64x2SConvertI32x4Low
            | IrOpcodeValue::I64x2SConvertI32x4High
            | IrOpcodeValue::I64x2UConvertI32x4Low
            | IrOpcodeValue::I64x2UConvertI32x4High
            | IrOpcodeValue::I64x2BitMask
            | IrOpcodeValue::I64x2Shl
            | IrOpcodeValue::I64x2ShrS
            | IrOpcodeValue::I64x2Add
            | IrOpcodeValue::I64x2Sub
            | IrOpcodeValue::I64x2Mul
            | IrOpcodeValue::I64x2Eq
            | IrOpcodeValue::I64x2Ne
            | IrOpcodeValue::I64x2GtS
            | IrOpcodeValue::I64x2GeS
            | IrOpcodeValue::I64x2ShrU
            | IrOpcodeValue::I64x2ExtMulLowI32x4S
            | IrOpcodeValue::I64x2ExtMulHighI32x4S
            | IrOpcodeValue::I64x2ExtMulLowI32x4U
            | IrOpcodeValue::I64x2ExtMulHighI32x4U
            | IrOpcodeValue::I32x4Splat
            | IrOpcodeValue::I32x4ExtractLane
            | IrOpcodeValue::I32x4ReplaceLane
            | IrOpcodeValue::I32x4MoveLane
            | IrOpcodeValue::I32x4SConvertF32x4
            | IrOpcodeValue::I32x4SConvertI16x8Low
            | IrOpcodeValue::I32x4SConvertI16x8High
            | IrOpcodeValue::I32x4Neg
            | IrOpcodeValue::I32x4Shl
            | IrOpcodeValue::I32x4ShrS
            | IrOpcodeValue::I32x4Add
            | IrOpcodeValue::I32x4Sub
            | IrOpcodeValue::I32x4Mul
            | IrOpcodeValue::I32x4MinS
            | IrOpcodeValue::I32x4MaxS
            | IrOpcodeValue::I32x4Eq
            | IrOpcodeValue::I32x4Ne
            | IrOpcodeValue::I32x4LtS
            | IrOpcodeValue::I32x4LeS
            | IrOpcodeValue::I32x4GtS
            | IrOpcodeValue::I32x4GeS
            | IrOpcodeValue::I32x4UConvertF32x4
            | IrOpcodeValue::I32x4UConvertI16x8Low
            | IrOpcodeValue::I32x4UConvertI16x8High
            | IrOpcodeValue::I32x4ShrU
            | IrOpcodeValue::I32x4MinU
            | IrOpcodeValue::I32x4MaxU
            | IrOpcodeValue::I32x4LtU
            | IrOpcodeValue::I32x4LeU
            | IrOpcodeValue::I32x4GtU
            | IrOpcodeValue::I32x4GeU
            | IrOpcodeValue::I32x4Abs
            | IrOpcodeValue::I32x4BitMask
            | IrOpcodeValue::I32x4DotI16x8S
            | IrOpcodeValue::I32x4DotI8x16S
            | IrOpcodeValue::I32x4AddPairwise
            | IrOpcodeValue::I32x4ExtMulLowI16x8S
            | IrOpcodeValue::I32x4ExtMulHighI16x8S
            | IrOpcodeValue::I32x4ExtMulLowI16x8U
            | IrOpcodeValue::I32x4ExtMulHighI16x8U
            | IrOpcodeValue::I32x4ExtAddPairwiseI16x8S
            | IrOpcodeValue::I32x4ExtAddPairwiseI16x8U
            | IrOpcodeValue::I32x4TruncSatF64x2SZero
            | IrOpcodeValue::I32x4TruncSatF64x2UZero
            | IrOpcodeValue::I16x8Splat
            | IrOpcodeValue::I16x8ExtractLaneU
            | IrOpcodeValue::I16x8ExtractLaneS
            | IrOpcodeValue::I16x8ReplaceLane
            | IrOpcodeValue::I16x8MoveLane
            | IrOpcodeValue::I16x8SConvertI8x16Low
            | IrOpcodeValue::I16x8SConvertI8x16High
            | IrOpcodeValue::I16x8Neg
            | IrOpcodeValue::I16x8Shl
            | IrOpcodeValue::I16x8ShrS
            | IrOpcodeValue::I16x8SConvertI32x4
            | IrOpcodeValue::I16x8Add
            | IrOpcodeValue::I16x8AddSatS
            | IrOpcodeValue::I16x8Sub
            | IrOpcodeValue::I16x8SubSatS
            | IrOpcodeValue::I16x8Mul
            | IrOpcodeValue::I16x8MinS
            | IrOpcodeValue::I16x8MaxS
            | IrOpcodeValue::I16x8Eq
            | IrOpcodeValue::I16x8Ne
            | IrOpcodeValue::I16x8LtS
            | IrOpcodeValue::I16x8LeS
            | IrOpcodeValue::I16x8GtS
            | IrOpcodeValue::I16x8GeS
            | IrOpcodeValue::I16x8UConvertI8x16Low
            | IrOpcodeValue::I16x8UConvertI8x16High
            | IrOpcodeValue::I16x8ShrU
            | IrOpcodeValue::I16x8UConvertI32x4
            | IrOpcodeValue::I16x8AddSatU
            | IrOpcodeValue::I16x8SubSatU
            | IrOpcodeValue::I16x8MinU
            | IrOpcodeValue::I16x8MaxU
            | IrOpcodeValue::I16x8LtU
            | IrOpcodeValue::I16x8LeU
            | IrOpcodeValue::I16x8GtU
            | IrOpcodeValue::I16x8GeU
            | IrOpcodeValue::I16x8RoundingAverageU
            | IrOpcodeValue::I16x8Q15MulRSatS
            | IrOpcodeValue::I16x8Abs
            | IrOpcodeValue::I16x8BitMask
            | IrOpcodeValue::I16x8ExtMulLowI8x16S
            | IrOpcodeValue::I16x8ExtMulHighI8x16S
            | IrOpcodeValue::I16x8ExtMulLowI8x16U
            | IrOpcodeValue::I16x8ExtMulHighI8x16U
            | IrOpcodeValue::I16x8ExtAddPairwiseI8x16S
            | IrOpcodeValue::I16x8ExtAddPairwiseI8x16U
            | IrOpcodeValue::I8x16Splat
            | IrOpcodeValue::I8x16ExtractLaneU
            | IrOpcodeValue::I8x16ExtractLaneS
            | IrOpcodeValue::I8x16ReplaceLane
            | IrOpcodeValue::I8x16MoveLane
            | IrOpcodeValue::I8x16SConvertI16x8
            | IrOpcodeValue::I8x16Neg
            | IrOpcodeValue::I8x16Shl
            | IrOpcodeValue::I8x16ShrS
            | IrOpcodeValue::I8x16Add
            | IrOpcodeValue::I8x16AddSatS
            | IrOpcodeValue::I8x16Sub
            | IrOpcodeValue::I8x16SubSatS
            | IrOpcodeValue::I8x16MinS
            | IrOpcodeValue::I8x16MaxS
            | IrOpcodeValue::I8x16Eq
            | IrOpcodeValue::I8x16Ne
            | IrOpcodeValue::I8x16LtS
            | IrOpcodeValue::I8x16LeS
            | IrOpcodeValue::I8x16GtS
            | IrOpcodeValue::I8x16GeS
            | IrOpcodeValue::I8x16UConvertI16x8
            | IrOpcodeValue::I8x16AddSatU
            | IrOpcodeValue::I8x16SubSatU
            | IrOpcodeValue::I8x16ShrU
            | IrOpcodeValue::I8x16MinU
            | IrOpcodeValue::I8x16MaxU
            | IrOpcodeValue::I8x16LtU
            | IrOpcodeValue::I8x16LeU
            | IrOpcodeValue::I8x16GtU
            | IrOpcodeValue::I8x16GeU
            | IrOpcodeValue::I8x16RoundingAverageU
            | IrOpcodeValue::I8x16Popcnt
            | IrOpcodeValue::I8x16Abs
            | IrOpcodeValue::I8x16BitMask
            | IrOpcodeValue::S128Zero
            | IrOpcodeValue::S128Const
            | IrOpcodeValue::S128Not
            | IrOpcodeValue::S128And
            | IrOpcodeValue::S128Or
            | IrOpcodeValue::S128Xor
            | IrOpcodeValue::S128Select
            | IrOpcodeValue::S128AndNot
            | IrOpcodeValue::I8x16Swizzle
            | IrOpcodeValue::I8x16RelaxedLaneSelect
            | IrOpcodeValue::I16x8RelaxedLaneSelect
            | IrOpcodeValue::I32x4RelaxedLaneSelect
            | IrOpcodeValue::I64x2RelaxedLaneSelect
            | IrOpcodeValue::F32x4RelaxedMin
            | IrOpcodeValue::F32x4RelaxedMax
            | IrOpcodeValue::F64x2RelaxedMin
            | IrOpcodeValue::F64x2RelaxedMax
            | IrOpcodeValue::I32x4RelaxedTruncF32x4S
            | IrOpcodeValue::I32x4RelaxedTruncF32x4U
            | IrOpcodeValue::I32x4RelaxedTruncF64x2SZero
            | IrOpcodeValue::I32x4RelaxedTruncF64x2UZero
            | IrOpcodeValue::I16x8RelaxedQ15MulRS
            | IrOpcodeValue::I16x8DotI8x16I7x16S
            | IrOpcodeValue::I32x4DotI8x16I7x16AddS
            | IrOpcodeValue::I8x16AddReduce
            | IrOpcodeValue::I16x8AddReduce
            | IrOpcodeValue::I32x4AddReduce
            | IrOpcodeValue::I64x2AddReduce
            | IrOpcodeValue::F32x4AddReduce
            | IrOpcodeValue::F64x2AddReduce
            | IrOpcodeValue::I8x16Shuffle
            | IrOpcodeValue::I8x8Shuffle
            | IrOpcodeValue::I8x4Shuffle
            | IrOpcodeValue::I8x2Shuffle
            | IrOpcodeValue::I8x1Shuffle
            | IrOpcodeValue::V128AnyTrue
            | IrOpcodeValue::I64x2AllTrue
            | IrOpcodeValue::I32x4AllTrue
            | IrOpcodeValue::I16x8AllTrue
            | IrOpcodeValue::I8x16AllTrue
            | IrOpcodeValue::LoadTransform
            | IrOpcodeValue::LoadLane
            | IrOpcodeValue::StoreLane => {
                // TODO(rossberg): Check.
            }
        }
    }
}

impl Verifier {
    pub unsafe fn run(
        graph: Ptr<TFGraph>,
        typing: VerifierTyping,
        check_inputs: CheckInputs,
        code_type: VerifierCodeType,
    ) {
        check_not_null!(graph.start(), c"(graph->start()) != nullptr");
        check_not_null!(graph.end(), c"(graph->end()) != nullptr");
        rt::object!(zone = Zone::construct(graph.zone().allocator(), c"Run".p()));
        let visitor = VerifierVisitor::new(zone, typing, check_inputs, code_type);
        rt::local!(all = AllNodes::construct(zone, graph, true));
        for node in rt::values(all.reachable.begin_mut(), all.reachable.end_mut()) {
            visitor.check(node, all);
        }
        // Check the uniqueness of projections.
        for proj in rt::values(all.reachable.begin_mut(), all.reachable.end_mut()) {
            if !matches!(proj.opcode(), IrOpcodeValue::Projection) {
                continue;
            }
            let node = proj.input_at(0);
            let range = node.uses();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let other = begin.deref();
                if all.is_live(other)
                    && other != proj
                    && matches!(other.opcode(), IrOpcodeValue::Projection)
                    && other.input_at(0) == node
                    && projection_index_of(other.op()) == projection_index_of(proj.op())
                {
                    v8_fatal(
                        c"Node #%d:%s has duplicate projections #%d and #%d".p(),
                        rt::va!(node.id(), node.op().mnemonic(), proj.id(), other.id()),
                    );
                }
                begin.inc();
            }
        }
    }
}

// -----------------------------------------------------------------------------

pub unsafe fn has_dominating_def(
    schedule: Ptr<Schedule>,
    node: Ptr<Node>,
    container: Ptr<BasicBlock>,
    use_block: Ptr<BasicBlock>,
    mut use_pos: i32,
) -> bool {
    let mut block = use_block;
    loop {
        while use_pos >= 0 {
            if block.node_at(use_pos as usize) == node {
                return true;
            }
            use_pos -= 1;
        }
        block = block.dominator();
        if block.is_null() {
            break;
        }
        use_pos = (block.node_count() as i32).wrapping_sub(1);
        if node == block.control_input() {
            return true;
        }
    }
    false
}

pub unsafe fn dominates(schedule: Ptr<Schedule>, dominator: Ptr<Node>, dominatee: Ptr<Node>) -> bool {
    let dom = schedule.block(dominator);
    let mut sub = schedule.block(dominatee);
    while !sub.is_null() {
        if sub == dom {
            return true;
        }
        sub = sub.dominator();
    }
    false
}

pub unsafe fn check_inputs_dominate(
    schedule: Ptr<Schedule>,
    block: Ptr<BasicBlock>,
    node: Ptr<Node>,
    mut use_pos: i32,
) {
    let mut j = node.op().value_input_count().wrapping_sub(1);
    while j >= 0 {
        let mut use_block = block;
        if matches!(node.opcode(), IrOpcodeValue::Phi) {
            use_block = use_block.predecessor_at(j as usize);
            use_pos = (use_block.node_count() as i32).wrapping_sub(1);
        }
        let input = node.input_at(j);
        if !has_dominating_def(schedule, node.input_at(j), block, use_block, use_pos) {
            v8_fatal(
                c"Node #%d:%s in B%d is not dominated by input@%d #%d:%s".p(),
                rt::va!(node.id(), node.op().mnemonic(), block.rpo_number(), j, input.id(), input.op().mnemonic()),
            );
        }
        j -= 1;
    }
    // Ensure that nodes are dominated by their control inputs;
    // End is an exception, as unreachable blocks resulting from kMerge
    // are not in the RPO.
    if node.op().control_input_count() == 1 && !matches!(node.opcode(), IrOpcodeValue::End) {
        let ctl = NodeProperties::get_control_input(node, 0);
        if !dominates(schedule, ctl, node) {
            v8_fatal(
                c"Node #%d:%s in B%d is not dominated by control input #%d:%s".p(),
                rt::va!(node.id(), node.op().mnemonic(), block.rpo_number(), ctl.id(), ctl.op().mnemonic()),
            );
        }
    }
}

impl ScheduleVerifier {
    pub unsafe fn run(schedule: Ptr<Schedule>) {
        let count = schedule.basic_block_count();
        rt::object!(tmp_zone = Zone::construct(schedule.zone().allocator(), c"Run".p()));
        let zone = tmp_zone;
        let start = schedule.start();
        let rpo_order = schedule.rpo_order_mut();
        // Verify the RPO order contains only blocks from this schedule.
        check_ge!(count, rpo_order.size(), c"count >= rpo_order->size()");
        let mut b = rpo_order.begin_mut();
        while b != rpo_order.end_mut() {
            check_eq!(*b, schedule.get_block_by_id((*b).id()), c"(*b) == schedule->GetBlockById((*b)->id())");
            // All predecessors and successors should be in rpo and in this schedule.
            let range = (*b).predecessors_mut();
            for at_1 in rt::each(range.begin_mut(), range.end_mut()) {
                let predecessor = *at_1;
                check_ge!(predecessor.rpo_number(), 0, c"predecessor->rpo_number() >= 0");
                check_eq!(
                    predecessor,
                    schedule.get_block_by_id(predecessor.id()),
                    c"predecessor == schedule->GetBlockById(predecessor->id())"
                );
            }
            let range_2 = (*b).successors_mut();
            for at_2 in rt::each(range_2.begin_mut(), range_2.end_mut()) {
                let successor = *at_2;
                check_ge!(successor.rpo_number(), 0, c"successor->rpo_number() >= 0");
                check_eq!(
                    successor,
                    schedule.get_block_by_id(successor.id()),
                    c"successor == schedule->GetBlockById(successor->id())"
                );
            }
            b = b.add(1);
        }
        // Verify RPO numbers of blocks.
        // Start should be first.
        let _cmp = start == *rpo_order.at_mut(0);
        rt::check!(_cmp, v8_fatal, c"start == rpo_order->at(0)");
        for b in 0..rpo_order.size() {
            let block = *rpo_order.at_mut(b);
            check_eq!(b as i32, block.rpo_number(), c"static_cast<int>(b) == block->rpo_number()");
            let dom = block.dominator();
            if b == 0 {
                // All blocks except start should have a dominator.
                check_null!(dom, c"(dom) == nullptr");
            } else {
                // Check that the immediate dominator appears somewhere before the block.
                check_not_null!(dom, c"(dom) != nullptr");
                check_lt!(dom.rpo_number(), block.rpo_number(), c"dom->rpo_number() < block->rpo_number()");
            }
        }
        // Verify that all blocks reachable from start are in the RPO.
        rt::local!(marked = BitVector::construct_with_length(count as i32, zone));
        {
            rt::scoped!(ZoneQueue<Ptr<BasicBlock>>, queue = ZoneQueue::<Ptr<BasicBlock>>::new(zone));
            queue.push_copy(start.p());
            (*marked).add(start.id().to_int());
            while !queue.empty() {
                let block = *queue.front();
                queue.pop();
                let mut s: usize = 0;
                while s < block.successor_count() {
                    let succ = block.successor_at(s);
                    if !marked.contains(succ.id().to_int()) {
                        (*marked).add(succ.id().to_int());
                        queue.push_copy(succ.p());
                    }
                    s += 1;
                }
            }
        }
        // Verify marked blocks are in the RPO.
        for i in 0..count as i32 {
            let block = schedule.get_block_by_id(BasicBlockId::from_int(i));
            if marked.contains(i) {
                check_ge!(block.rpo_number(), 0, c"block->rpo_number() >= 0");
                check_eq!(
                    block,
                    *rpo_order.at_mut(block.rpo_number() as usize),
                    c"block == rpo_order->at(block->rpo_number())"
                );
            }
        }
        // Verify RPO blocks are marked.
        for b in 0..rpo_order.size() {
            check!(
                marked.contains((*rpo_order.at_mut(b)).id().to_int()),
                c"marked.Contains(rpo_order->at(b)->id().ToInt())"
            );
        }
        {
            // Verify the dominance relation.
            let dominators = ZoneVector::<Ptr<BitVector>>::new(zone);
            dominators.resize_with_value(count, Ptr::to(&mut Ptr::null()));
            // Compute a set of all the nodes that dominate a given node by using
            // a forward fixpoint. O(n^2).
            rt::scoped!(ZoneQueue<Ptr<BasicBlock>>, queue = ZoneQueue::<Ptr<BasicBlock>>::new(zone));
            queue.push_copy(start.p());
            *dominators.index_mut(start.id().to_size()).m() = zone.make_bit_vector(count as i32, zone);
            while !queue.empty() {
                let block = *queue.front();
                queue.pop();
                let block_doms = *dominators.index_mut(block.id().to_size());
                let idom = block.dominator();
                if !idom.is_null() && !block_doms.contains(idom.id().to_int()) {
                    v8_fatal(c"Block B%d is not dominated by B%d".p(), rt::va!(block.rpo_number(), idom.rpo_number()));
                }
                let mut s: usize = 0;
                while s < block.successor_count() {
                    let succ = block.successor_at(s);
                    let mut succ_doms = *dominators.index_mut(succ.id().to_size());
                    if succ_doms.is_null() {
                        // First time visiting the node. S.doms = B U B.doms
                        succ_doms = zone.make_bit_vector(count as i32, zone);
                        succ_doms.copy_from(block_doms);
                        (*succ_doms).add(block.id().to_int());
                        *dominators.index_mut(succ.id().to_size()).m() = succ_doms;
                        queue.push_copy(succ.p());
                    } else {
                        // Nth time visiting the successor. S.doms = S.doms ^ (B U B.doms)
                        let had = succ_doms.contains(block.id().to_int());
                        if had {
                            succ_doms.remove(block.id().to_int());
                        }
                        if succ_doms.intersect_is_changed(block_doms) {
                            queue.push_copy(succ.p());
                        }
                        if had {
                            (*succ_doms).add(block.id().to_int());
                        }
                    }
                    s += 1;
                }
            }
            // Verify the immediateness of dominators.
            let mut b = rpo_order.begin_mut();
            while b != rpo_order.end_mut() {
                'next: {
                    let block = *b;
                    let idom = block.dominator();
                    if idom.is_null() {
                        break 'next;
                    }
                    let block_doms = *dominators.index_mut(block.id().to_size());
                    let begin = block_doms.begin();
                    let end = block_doms.end();
                    while !begin.eq(end.base.p()) {
                        let id = begin.deref();
                        let dom = schedule.get_block_by_id(BasicBlockId::from_int(id));
                        if dom != idom && !(*dominators.index_mut(idom.id().to_size())).contains(dom.id().to_int()) {
                            v8_fatal(
                                c"Block B%d is not immediately dominated by B%d".p(),
                                rt::va!(block.rpo_number(), idom.rpo_number()),
                            );
                        }
                        begin.inc();
                    }
                }
                b = b.add(1);
            }
        }
        // Verify phis are placed in the block of their control input.
        let mut b = rpo_order.begin_mut();
        while b != rpo_order.end_mut() {
            let mut i = (*b).begin_mut();
            while i != (*b).end_mut() {
                'next: {
                    let phi = *i;
                    if !matches!(phi.opcode(), IrOpcodeValue::Phi) {
                        break 'next;
                    }
                    // TODO(titzer): Nasty special case. Phis from RawMachineAssembler
                    // schedules don't have control inputs.
                    if phi.input_count() > phi.op().value_input_count() {
                        let control = NodeProperties::get_control_input(phi, 0);
                        check!(
                            matches!(control.opcode(), IrOpcodeValue::Merge)
                                || matches!(control.opcode(), IrOpcodeValue::Loop),
                            c"control->opcode() == IrOpcode::kMerge || control->opcode() == IrOpcode::kLoop"
                        );
                        check_eq!(*b, schedule.block(control), c"(*b) == schedule->block(control)");
                    }
                }
                i = i.add(1);
            }
            b = b.add(1);
        }
        // Verify that all uses are dominated by their definitions.
        let mut b = rpo_order.begin_mut();
        while b != rpo_order.end_mut() {
            let block = *b;
            // Check inputs to control for this block.
            let control = block.control_input();
            if !control.is_null() {
                check_eq!(block, schedule.block(control), c"block == schedule->block(control)");
                check_inputs_dominate(schedule, block, control, (block.node_count() as i32).wrapping_sub(1));
            }
            // Check inputs for all nodes in the block.
            let mut i: usize = 0;
            while i < block.node_count() {
                let node = block.node_at(i);
                check_inputs_dominate(schedule, block, node, (i as i32).wrapping_sub(1));
                i += 1;
            }
            b = b.add(1);
        }
    }
}
