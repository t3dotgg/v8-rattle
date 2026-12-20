// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/verifier.cc, src/compiler/verifier.h

use crate::lib::ostream::{ostream, print_str};
use crate::lib::queue::queue;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::src::base::logging::{
    check, check_eq, check_ge, check_ge_2, check_gt, check_le_2, check_lt, check_ne_2, check_not_null, check_null,
    cmp_eq_impl_i32_lhs, cmp_eq_impl_i32_usize, cmp_eq_impl_ptr_8, cmp_eq_impl_ptr_9, fatal, unreachable, v8_fatal,
};
use crate::src::common::globals::MAX_SAFE_INTEGER;
use crate::src::compiler::all_nodes::AllNodes;
use crate::src::compiler::common_operator::{
    BranchSemantics, FrameState, StartNode, branch_parameters_of, if_value_parameters_of, parameter_index_of,
    projection_index_of, select_parameters_of, type_guard_type_of,
};
use crate::src::compiler::frame_states::{FrameStateFunctionInfo, FrameStateInfo, FrameStateType};
use crate::src::compiler::js_operator::{
    DefineNamedOwnPropertyParameters, FeedbackParameter, LoadGlobalParameters, PropertyAccess, StoreGlobalParameters,
    define_named_own_property_parameters_of, feedback_parameter_of, load_global_parameters_of, property_access_of,
    store_global_parameters_of,
};
use crate::src::compiler::node::{InputsConstIterator, Node, UseEdgesIterator, UsesConstIterator};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue, print_ir_opcode_value};
use crate::src::compiler::operator::{Operator, OperatorProperty, print_operator};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::schedule::{BasicBlock, BasicBlockId, Schedule};
use crate::src::compiler::state_values_utils::StateValuesAccess;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::{Type, print_type};
use crate::src::compiler::type_cache::TypeCache;
use crate::src::copies::base::logging::{cmp_eq_impl_ir_opcode_value, cmp_eq_impl_usize_2, cmp_ne_impl_ir_opcode_value};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::utils::bit_vector::{BitVector, BitVectorIterator, IteratorBase};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{BasicBlockVector, NodeVector, ZoneDeque, ZoneQueue, ZoneVector};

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
    pub zone: *mut Zone,
    pub typing: VerifierTyping,
    pub check_inputs: CheckInputs,
    pub code_type: VerifierCodeType,
}

impl VerifierVisitor {
    #[inline]
    pub unsafe fn new(
        z: *mut Zone,
        typed: VerifierTyping,
        check_inputs: CheckInputs,
        code_type: VerifierCodeType,
    ) -> Self {
        Self { zone: z, typing: typed, check_inputs, code_type }
    }

    #[inline]
    pub unsafe fn check_not_typed(this: *mut Self, node: *mut Node) {
        // Verification of simplified lowering sets types of many additional nodes.
        if V8_FLAGS.verify_simplified_lowering.to_bool() {
            return;
        }
        if NodeProperties::is_typed(node) {
            rt::object!(str_ = ostringstream::construct());
            print_str(
                print_operator(
                    print_str(
                        ostream::shl_u32(
                            print_str(str_ as *mut ostream, c"TypeError: node #".as_ptr()),
                            Node::id(node),
                        ),
                        c":".as_ptr(),
                    ),
                    Node::op(node),
                ),
                c" should never have a type".as_ptr(),
            );
            fatal!(
                t,
                c"%s".as_ptr(),
                string::c_str({
                    ostringstream::str(t.p(), str_);
                    t.live()
                })
            );
        }
    }

    #[inline]
    pub unsafe fn check_type_is(this: *mut Self, node: *mut Node, type_: Type) {
        if matches!((*this).typing, VerifierTyping::TYPED) && !Type::is(&NodeProperties::get_type(node), type_) {
            rt::object!(str_ = ostringstream::construct());
            print_type(
                print_str(
                    print_type(
                        print_str(
                            print_operator(
                                print_str(
                                    ostream::shl_u32(
                                        print_str(str_ as *mut ostream, c"TypeError: node #".as_ptr()),
                                        Node::id(node),
                                    ),
                                    c":".as_ptr(),
                                ),
                                Node::op(node),
                            ),
                            c" type ".as_ptr(),
                        ),
                        NodeProperties::get_type(node),
                    ),
                    c" is not ".as_ptr(),
                ),
                type_,
            );
            fatal!(
                t,
                c"%s".as_ptr(),
                string::c_str({
                    ostringstream::str(t.p(), str_);
                    t.live()
                })
            );
        }
    }

    #[inline]
    pub unsafe fn check_value_input_is(this: *mut Self, node: *mut Node, i: i32, type_: Type) {
        let input = NodeProperties::get_value_input(node, i);
        if matches!((*this).typing, VerifierTyping::TYPED) && !Type::is(&NodeProperties::get_type(input), type_) {
            rt::object!(str_ = ostringstream::construct());
            print_type(
                print_str(
                    print_type(
                        print_str(
                            print_str(
                                print_str(
                                    print_ir_opcode_value(
                                        print_str(
                                            ostream::shl_i32(
                                                print_str(
                                                    print_operator(
                                                        print_str(
                                                            ostream::shl_u32(
                                                                print_str(
                                                                    str_ as *mut ostream,
                                                                    c"TypeError: node #".as_ptr(),
                                                                ),
                                                                Node::id(node),
                                                            ),
                                                            c":".as_ptr(),
                                                        ),
                                                        Node::op(node),
                                                    ),
                                                    c"(input @".as_ptr(),
                                                ),
                                                i,
                                            ),
                                            c" = ".as_ptr(),
                                        ),
                                        Node::opcode(input),
                                    ),
                                    c":".as_ptr(),
                                ),
                                Operator::mnemonic(Node::op(input)),
                            ),
                            c") type ".as_ptr(),
                        ),
                        NodeProperties::get_type(input),
                    ),
                    c" is not ".as_ptr(),
                ),
                type_,
            );
            fatal!(
                t,
                c"%s".as_ptr(),
                string::c_str({
                    ostringstream::str(t.p(), str_);
                    t.live()
                })
            );
        }
    }

    #[inline]
    pub unsafe fn check_output(this: *mut Self, node: *mut Node, use_: *mut Node, count: i32, kind: *const i8) {
        if count <= 0 {
            rt::object!(str_ = ostringstream::construct());
            print_operator(
                print_str(
                    ostream::shl_u32(
                        print_str(
                            print_str(
                                print_str(
                                    print_operator(
                                        print_str(
                                            ostream::shl_u32(
                                                print_str(str_ as *mut ostream, c"GraphError: node #".as_ptr()),
                                                Node::id(node),
                                            ),
                                            c":".as_ptr(),
                                        ),
                                        Node::op(node),
                                    ),
                                    c" does not produce ".as_ptr(),
                                ),
                                kind,
                            ),
                            c" output used by node #".as_ptr(),
                        ),
                        Node::id(use_),
                    ),
                    c":".as_ptr(),
                ),
                Node::op(use_),
            );
            fatal!(
                t,
                c"%s".as_ptr(),
                string::c_str({
                    ostringstream::str(t.p(), str_);
                    t.live()
                })
            );
        }
    }

    pub unsafe fn check_switch(this: *mut Self, node: *mut Node, all: *const AllNodes) {
        // Count the number of {IfValue} uses.
        let mut case_count: i32 = 0;
        let mut expect_default = true;
        // Data structure to check that each {IfValue} has a unique value.
        rt::scoped!(UnorderedSetI32EqualTo, if_value_parameters = UnorderedSetI32EqualTo::new());
        let uses = Node::uses(node);
        let mut begin = uses.begin();
        let end = uses.end();
        while begin.ne(end) {
            let use_ = begin.deref() as *const Node;
            check!(AllNodes::is_live(all, use_), c"all.IsLive(use)");
            match Node::opcode(use_) {
                IrOpcodeValue::IfValue => {
                    // Check if each value is unique.
                    check!(
                        UnorderedSetI32EqualTo::emplace::<i32, i32>(
                            &raw mut if_value_parameters,
                            &mut (*if_value_parameters_of(Node::op(use_))).value()
                        )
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
                        c"Switch #%d illegally used by #%d:%s".as_ptr(),
                        rt::va!(Node::id(node), Node::id(use_), Operator::mnemonic(Node::op(use_))),
                    );
                }
            }
            UsesConstIterator::inc(&raw mut begin);
        }
        check!(!expect_default, c"!expect_default");
        // + 1 because of the one {IfDefault}.
        check_eq!(
            Operator::control_output_count(Node::op(node)),
            case_count.wrapping_add(1),
            c"node->op()->ControlOutputCount() == case_count + 1"
        );
        Self::check_not_typed(this, node);
    }

    pub unsafe fn check(this: *mut Self, node: *mut Node, all: *const AllNodes) {
        let value_count = Operator::value_input_count(Node::op(node));
        let context_count = OperatorProperties::get_context_input_count(Node::op(node));
        let frame_state_count = OperatorProperties::get_frame_state_input_count(Node::op(node));
        let effect_count = Operator::effect_input_count(Node::op(node));
        let control_count = Operator::control_input_count(Node::op(node));
        // Verify number of inputs matches up.
        let mut input_count = value_count.wrapping_add(context_count).wrapping_add(frame_state_count);
        if matches!((*this).check_inputs, CheckInputs::All) {
            input_count = input_count.wrapping_add(effect_count.wrapping_add(control_count));
        }
        check_eq!(input_count, Node::input_count(node), c"input_count == node->InputCount()");
        // If this node has any effect outputs, make sure that it is
        // consumed as an effect input somewhere else.
        if Operator::effect_output_count(Node::op(node)) > 0 {}
        // Verify that frame state has been inserted for the nodes that need it.
        for _ in 0..frame_state_count {
            let frame_state = NodeProperties::get_frame_state_input(node);
            // FrameState uses Start as a sentinel.
            rt::check!(matches!(Node::opcode(frame_state), IrOpcodeValue::FrameState) || (matches!(Node::opcode(node), IrOpcodeValue::FrameState) && matches!(Node::opcode(frame_state), IrOpcodeValue::Start)), v8_fatal, c"frame_state->opcode() == IrOpcode::kFrameState || (node->opcode() == IrOpcode::kFrameState && frame_state->opcode() == IrOpcode::kStart)");
        }
        // Verify all value inputs actually produce a value.
        for i in 0..value_count {
            let value = NodeProperties::get_value_input(node, i);
            Self::check_output(this, value, node, Operator::value_output_count(Node::op(value)), c"value".as_ptr());
            // Verify that only parameters and projections can have input nodes with
            // multiple outputs.
            check!(matches!(Node::opcode(node), IrOpcodeValue::Parameter) || matches!(Node::opcode(node), IrOpcodeValue::Projection) || Operator::value_output_count(Node::op(value)) <= 1, c"node->opcode() == IrOpcode::kParameter || node->opcode() == IrOpcode::kProjection || value->op()->ValueOutputCount() <= 1");
        }
        // Verify all context inputs are value nodes.
        for _ in 0..context_count {
            let context = NodeProperties::get_context_input(node);
            Self::check_output(
                this,
                context,
                node,
                Operator::value_output_count(Node::op(context)),
                c"context".as_ptr(),
            );
        }
        if matches!((*this).check_inputs, CheckInputs::All) {
            // Verify all effect inputs actually have an effect.
            for _ in 0..effect_count {
                let effect = NodeProperties::get_effect_input(node, 0);
                Self::check_output(
                    this,
                    effect,
                    node,
                    Operator::effect_output_count(Node::op(effect)),
                    c"effect".as_ptr(),
                );
            }
            // Verify all control inputs are control nodes.
            for i in 0..control_count {
                let control = NodeProperties::get_control_input(node, i);
                Self::check_output(
                    this,
                    control,
                    node,
                    Operator::control_output_count(Node::op(control)),
                    c"control".as_ptr(),
                );
            }
            // Verify that nodes that can throw either have both IfSuccess/IfException
            // projections as the only control uses or no projections at all.
            if !Operator::has_property(Node::op(node), OperatorProperty::NoThrow) {
                let mut discovered_if_exception: *mut Node = std::ptr::null_mut::<Node>();
                let mut discovered_if_success: *mut Node = std::ptr::null_mut::<Node>();
                let mut discovered_direct_use: *mut Node = std::ptr::null_mut::<Node>();
                let mut total_number_of_control_uses: i32 = 0;
                let range = Node::use_edges(node);
                let mut begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    'next: {
                        let edge = begin.deref();
                        if !NodeProperties::is_control_edge(edge) {
                            break 'next;
                        }
                        total_number_of_control_uses = total_number_of_control_uses.wrapping_add(1);
                        let control_use = edge.from();
                        if matches!(Node::opcode(control_use), IrOpcodeValue::IfSuccess) {
                            // Only one allowed.
                            rt::check!(
                                discovered_if_success.is_null(),
                                v8_fatal,
                                c"(discovered_if_success) == nullptr"
                            );
                            discovered_if_success = control_use;
                        } else if matches!(Node::opcode(control_use), IrOpcodeValue::IfException) {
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
                    UseEdgesIterator::inc(&raw mut begin);
                }
                if !discovered_if_success.is_null() && discovered_if_exception.is_null() {
                    v8_fatal(
                        c"#%d:%s should be followed by IfSuccess/IfException, but is only followed by single #%d:%s"
                            .as_ptr(),
                        rt::va!(
                            Node::id(node),
                            Operator::mnemonic(Node::op(node)),
                            Node::id(discovered_if_success),
                            Operator::mnemonic(Node::op(discovered_if_success))
                        ),
                    );
                }
                if !discovered_if_exception.is_null() && discovered_if_success.is_null() {
                    v8_fatal(
                        c"#%d:%s should be followed by IfSuccess/IfException, but is only followed by single #%d:%s"
                            .as_ptr(),
                        rt::va!(
                            Node::id(node),
                            Operator::mnemonic(Node::op(node)),
                            Node::id(discovered_if_exception),
                            Operator::mnemonic(Node::op(discovered_if_exception))
                        ),
                    );
                }
                if (!discovered_if_success.is_null() || !discovered_if_exception.is_null())
                    && total_number_of_control_uses != 2
                {
                    v8_fatal(c"#%d:%s if followed by IfSuccess/IfException, there should be no direct control uses, but direct use #%d:%s was found".as_ptr(), rt::va!(Node::id(node), Operator::mnemonic(Node::op(node)), Node::id(discovered_direct_use), Operator::mnemonic(Node::op(discovered_direct_use))));
                }
            }
        }
        match Node::opcode(node) {
            IrOpcodeValue::Start => {
                // Start has no inputs.
                check_eq!(0, input_count, c"0 == input_count");
                // Type is a tuple.
                // TODO(rossberg): Multiple outputs are currently typed as Internal.
                Self::check_type_is(this, node, Type::internal());
                // Check that parameters are unique. We need this because the register
                // allocator gets confused when there are two identical parameters which
                // are both hard-assigned to the same register (such as the instance
                // parameter in wasm).
                rt::scoped!(UnorderedSetI32EqualTo, param_indices = UnorderedSetI32EqualTo::new());
                let range = Node::uses(node);
                let mut begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let use_ = begin.deref();
                    if AllNodes::is_live(all, use_) && matches!(Node::opcode(use_), IrOpcodeValue::Parameter) {
                        let index = parameter_index_of(Node::op(use_));
                        let _cmp = cmp_eq_impl_i32_lhs::<usize>(
                            UnorderedSetI32EqualTo::count(&raw const param_indices, &raw const index),
                            0,
                        );
                        rt::check!(_cmp, v8_fatal, c"param_indices.count(index) == 0");
                        UnorderedSetI32EqualTo::insert_copy(&raw mut param_indices, &raw const index);
                    }
                    UsesConstIterator::inc(&raw mut begin);
                }
            }
            IrOpcodeValue::End => {
                // End has no outputs.
                check_eq!(0, Operator::value_output_count(Node::op(node)), c"0 == node->op()->ValueOutputCount()");
                check_eq!(0, Operator::effect_output_count(Node::op(node)), c"0 == node->op()->EffectOutputCount()");
                check_eq!(0, Operator::control_output_count(Node::op(node)), c"0 == node->op()->ControlOutputCount()");
                // All inputs are graph terminators.
                let range = Node::inputs(node);
                let mut begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let input = begin.deref() as *const Node;
                    check!(
                        IrOpcode::is_graph_terminator(Node::opcode(input)),
                        c"IrOpcode::IsGraphTerminator(input->opcode())"
                    );
                    InputsConstIterator::inc(&raw mut begin);
                }
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::Dead => {
                // Dead is never connected to the graph.
                unreachable!();
            }
            IrOpcodeValue::DeadValue => {
                Self::check_value_input_is(this, node, 0, Type::none());
                check_ne_2!(
                    NodeProperties::get_value_input(node, 0),
                    node,
                    c"NodeProperties::GetValueInput(node, 0) != node"
                );
                Self::check_type_is(this, node, Type::none());
            }
            IrOpcodeValue::Unreachable => {
                Self::check_type_is(this, node, Type::none());
                let range = Node::use_edges(node);
                let mut begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let edge = begin.deref();
                    let use_ = edge.from();
                    if NodeProperties::is_value_edge(edge) && AllNodes::is_live(all, use_) {
                        // {Unreachable} nodes can only be used by {DeadValue}, because they
                        // don't actually produce a value.
                        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::DeadValue, Node::opcode(use_));
                        rt::check!(_cmp, v8_fatal, c"IrOpcode::kDeadValue == use->opcode()");
                    }
                    UseEdgesIterator::inc(&raw mut begin);
                }
            }
            IrOpcodeValue::Branch => {
                // Branch uses are if_true and if_false.
                let mut count_true: i32 = 0;
                let mut count_false: i32 = 0;
                let range = Node::uses(node);
                let mut begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let use_ = begin.deref() as *const Node;
                    check!(AllNodes::is_live(all, use_) && (matches!(Node::opcode(use_), IrOpcodeValue::IfTrue) || matches!(Node::opcode(use_), IrOpcodeValue::IfFalse)), c"all.IsLive(use) && (use->opcode() == IrOpcode::kIfTrue || use->opcode() == IrOpcode::kIfFalse)");
                    if matches!(Node::opcode(use_), IrOpcodeValue::IfTrue) {
                        count_true = count_true.wrapping_add(1);
                    }
                    if matches!(Node::opcode(use_), IrOpcodeValue::IfFalse) {
                        count_false = count_false.wrapping_add(1);
                    }
                    UsesConstIterator::inc(&raw mut begin);
                }
                check_eq!(1, count_true, c"1 == count_true");
                check_eq!(1, count_false, c"1 == count_false");
                match (*branch_parameters_of(Node::op(node))).semantics() {
                    BranchSemantics::JS | BranchSemantics::Unspecified => {
                        // The condition must be a Boolean.
                        Self::check_value_input_is(this, node, 0, Type::boolean());
                    }
                    BranchSemantics::Machine => {
                        Self::check_value_input_is(this, node, 0, Type::machine());
                    }
                }
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::IfTrue | IrOpcodeValue::IfFalse => {
                let control = NodeProperties::get_control_input(node, 0);
                let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::Branch, Node::opcode(control));
                rt::check!(_cmp, v8_fatal, c"IrOpcode::kBranch == control->opcode()");
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::IfSuccess => {
                // if_success and if_exception continuation only on throwing nodes.
                let input = NodeProperties::get_control_input(node, 0);
                check!(
                    !Operator::has_property(Node::op(input), OperatorProperty::NoThrow),
                    c"!input->op()->HasProperty(Operator::kNoThrow)"
                );
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::IfException => {
                // if_success and if_exception continuation only on throwing nodes.
                let input = NodeProperties::get_control_input(node, 0);
                check!(
                    !Operator::has_property(Node::op(input), OperatorProperty::NoThrow),
                    c"!input->op()->HasProperty(Operator::kNoThrow)"
                );
                Self::check_type_is(this, node, Type::any());
            }
            IrOpcodeValue::Switch => {
                Self::check_switch(this, node, all);
            }
            IrOpcodeValue::IfValue | IrOpcodeValue::IfDefault => {
                let _cmp = cmp_eq_impl_ir_opcode_value(
                    IrOpcodeValue::Switch,
                    Node::opcode(NodeProperties::get_control_input(node, 0)),
                );
                rt::check!(_cmp, v8_fatal, c"IrOpcode::kSwitch == NodeProperties::GetControlInput(node)->opcode()");
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::Loop => {
                check_eq!(control_count, input_count, c"control_count == input_count");
                Self::check_not_typed(this, node);
                // All loops need to be connected to a {Terminate} node to ensure they
                // stay connected to the graph end.
                let mut has_terminate = false;
                let range = Node::uses(node);
                let mut begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let use_ = begin.deref() as *const Node;
                    if AllNodes::is_live(all, use_) && matches!(Node::opcode(use_), IrOpcodeValue::Terminate) {
                        has_terminate = true;
                        break;
                    }
                    UsesConstIterator::inc(&raw mut begin);
                }
                check!(has_terminate, c"has_terminate");
            }
            IrOpcodeValue::Merge => {
                check_eq!(control_count, input_count, c"control_count == input_count");
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::DeoptimizeIf
            | IrOpcodeValue::DeoptimizeUnless
            | IrOpcodeValue::Plug
            | IrOpcodeValue::TrapIf
            | IrOpcodeValue::TrapUnless
            | IrOpcodeValue::Assert => {
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::Deoptimize | IrOpcodeValue::Return | IrOpcodeValue::Throw => {
                // Deoptimize, Return and Throw uses are End.
                let range = Node::uses(node);
                let mut begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let use_ = begin.deref() as *const Node;
                    if AllNodes::is_live(all, use_) {
                        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::End, Node::opcode(use_));
                        rt::check!(_cmp, v8_fatal, c"IrOpcode::kEnd == use->opcode()");
                    }
                    UsesConstIterator::inc(&raw mut begin);
                }
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::Terminate => {
                // Terminates take one loop and effect.
                check_eq!(1, control_count, c"1 == control_count");
                check_eq!(1, effect_count, c"1 == effect_count");
                check_eq!(2, input_count, c"2 == input_count");
                let _cmp = cmp_eq_impl_ir_opcode_value(
                    IrOpcodeValue::Loop,
                    Node::opcode(NodeProperties::get_control_input(node, 0)),
                );
                rt::check!(_cmp, v8_fatal, c"IrOpcode::kLoop == NodeProperties::GetControlInput(node)->opcode()");
                // Terminate uses are End.
                let range = Node::uses(node);
                let mut begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let use_ = begin.deref() as *const Node;
                    if AllNodes::is_live(all, use_) {
                        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::End, Node::opcode(use_));
                        rt::check!(_cmp, v8_fatal, c"IrOpcode::kEnd == use->opcode()");
                    }
                    UsesConstIterator::inc(&raw mut begin);
                }
                Self::check_not_typed(this, node);
            }
            // Common operators
            // ----------------
            IrOpcodeValue::Parameter => {
                // Parameters have the start node as inputs.
                check_eq!(1, input_count, c"1 == input_count");
                // Parameter has an input that produces enough values.
                let index = parameter_index_of(Node::op(node));
                let start = StartNode::new(NodeProperties::get_value_input(node, 0));
                // Currently, parameter indices start at -1 instead of 0.
                check_le_2!(-1, index, c"-1 <= index");
                check_le_2!(
                    index,
                    start.last_parameter_index_maybe_non_standard_layout(),
                    c"index <= start.LastParameterIndex_MaybeNonStandardLayout()"
                );
                Self::check_type_is(this, node, Type::any());
            }
            // TODO(turbofan): rename Word32Constant?
            IrOpcodeValue::Int32Constant | IrOpcodeValue::Int64Constant => {
                // TODO(turbofan): rename word64_constant?
                // Constants have no inputs.
                check_eq!(0, input_count, c"0 == input_count");
                // Wasm numeric constants have types. However, since wasm only gets
                // verified in untyped mode, we do not need to check that the types match.
                // TODO(manoskouk): Verify the type if wasm runs in typed mode.
                if !matches!((*this).code_type, VerifierCodeType::Wasm) {
                    Self::check_type_is(this, node, Type::machine());
                }
            }
            IrOpcodeValue::Float32Constant | IrOpcodeValue::Float64Constant => {
                // Constants have no inputs.
                check_eq!(0, input_count, c"0 == input_count");
                // Wasm numeric constants have types. However, since wasm only gets
                // verified in untyped mode, we do not need to check that the types match.
                // TODO(manoskouk): Verify the type if wasm runs in typed mode.
                if !matches!((*this).code_type, VerifierCodeType::Wasm) {
                    Self::check_not_typed(this, node);
                }
            }
            IrOpcodeValue::TaggedIndexConstant
            | IrOpcodeValue::RelocatableInt32Constant
            | IrOpcodeValue::RelocatableInt64Constant => {
                // Constants have no inputs.
                check_eq!(0, input_count, c"0 == input_count");
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::NumberConstant => {
                // Constants have no inputs.
                check_eq!(0, input_count, c"0 == input_count");
                Self::check_type_is(this, node, Type::number());
            }
            IrOpcodeValue::HeapConstant
            | IrOpcodeValue::CompressedHeapConstant
            | IrOpcodeValue::TrustedHeapConstant => {
                // Constants have no inputs.
                check_eq!(0, input_count, c"0 == input_count");
                Self::check_type_is(this, node, Type::any());
            }
            IrOpcodeValue::ExternalConstant | IrOpcodeValue::PointerConstant => {
                // Constants have no inputs.
                check_eq!(0, input_count, c"0 == input_count");
                Self::check_type_is(this, node, Type::external_pointer());
            }
            IrOpcodeValue::OsrValue => {
                // OSR values have a value and a control input.
                check_eq!(1, control_count, c"1 == control_count");
                check_eq!(1, input_count, c"1 == input_count");
                // Type is merged from other values in the graph and could be any.
                Self::check_type_is(this, node, Type::any());
            }
            IrOpcodeValue::Projection => {
                // Projection has an input that produces enough values.
                let index = projection_index_of(Node::op(node)) as i32;
                let input = NodeProperties::get_value_input(node, 0);
                check_gt!(
                    Operator::value_output_count(Node::op(input)),
                    index,
                    c"input->op()->ValueOutputCount() > index"
                );
                Self::check_type_is(this, node, Type::any());
            }
            IrOpcodeValue::Select => {
                check_eq!(0, effect_count, c"0 == effect_count");
                check_eq!(0, control_count, c"0 == control_count");
                check_eq!(3, value_count, c"3 == value_count");
                match (*select_parameters_of(Node::op(node))).semantics() {
                    BranchSemantics::JS | BranchSemantics::Unspecified => {
                        // The condition must be a Boolean.
                        Self::check_value_input_is(this, node, 0, Type::boolean());
                    }
                    BranchSemantics::Machine => {
                        Self::check_value_input_is(this, node, 0, Type::machine());
                    }
                }
                Self::check_type_is(this, node, Type::any());
            }
            IrOpcodeValue::Phi => {
                // Phi input count matches parent control node.
                check_eq!(0, effect_count, c"0 == effect_count");
                check_eq!(1, control_count, c"1 == control_count");
                let control = NodeProperties::get_control_input(node, 0);
                check_eq!(
                    value_count,
                    Operator::control_input_count(Node::op(control)),
                    c"value_count == control->op()->ControlInputCount()"
                );
                check_eq!(input_count, 1i32.wrapping_add(value_count), c"input_count == 1 + value_count");
                // Type must be subsumed by all input types.
                // TODO(rossberg): for now at least, narrowing does not really hold.
                // for (int i = 0; i < value_count; ++i) {
                // CHECK(type_of(ValueInput(node, i))->Is(type_of(node)));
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
                    Operator::control_input_count(Node::op(control)),
                    c"effect_count == control->op()->ControlInputCount()"
                );
                check_eq!(input_count, 1i32.wrapping_add(effect_count), c"input_count == 1 + effect_count");
                // If the control input is a Merge, then make sure that at least one of
                // its usages is non-phi.
                if matches!(Node::opcode(control), IrOpcodeValue::Merge) {
                    let mut non_phi_use_found = false;
                    let range = Node::uses(control);
                    let mut begin = range.begin();
                    let end = range.end();
                    while begin.ne(end) {
                        let use_ = begin.deref();
                        if AllNodes::is_live(all, use_)
                            && !matches!(Node::opcode(use_), IrOpcodeValue::EffectPhi)
                            && !matches!(Node::opcode(use_), IrOpcodeValue::Phi)
                        {
                            non_phi_use_found = true;
                        }
                        UsesConstIterator::inc(&raw mut begin);
                    }
                    check!(non_phi_use_found, c"non_phi_use_found");
                }
            }
            IrOpcodeValue::LoopExit => {
                check_eq!(2, control_count, c"2 == control_count");
                let loop_ = NodeProperties::get_control_input(node, 1);
                let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::Loop, Node::opcode(loop_));
                rt::check!(_cmp, v8_fatal, c"IrOpcode::kLoop == loop->opcode()");
            }
            IrOpcodeValue::LoopExitValue => {
                check_eq!(1, control_count, c"1 == control_count");
                let loop_exit = NodeProperties::get_control_input(node, 0);
                let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::LoopExit, Node::opcode(loop_exit));
                rt::check!(_cmp, v8_fatal, c"IrOpcode::kLoopExit == loop_exit->opcode()");
            }
            IrOpcodeValue::LoopExitEffect => {
                check_eq!(1, control_count, c"1 == control_count");
                let loop_exit = NodeProperties::get_control_input(node, 0);
                let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::LoopExit, Node::opcode(loop_exit));
                rt::check!(_cmp, v8_fatal, c"IrOpcode::kLoopExit == loop_exit->opcode()");
            }
            IrOpcodeValue::Checkpoint => {
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::BeginRegion => {
                // TODO(rossberg): what are the constraints on these?
            }
            IrOpcodeValue::FinishRegion => {
                // TODO(rossberg): what are the constraints on these?
                // Type must be subsumed by input type.
                if matches!((*this).typing, VerifierTyping::TYPED) {
                    let val = NodeProperties::get_value_input(node, 0);
                    check!(
                        Type::is(&NodeProperties::get_type(val), NodeProperties::get_type(node)),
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
                check!(matches!(Node::opcode(state.parameters()), IrOpcodeValue::StateValues) || matches!(Node::opcode(state.parameters()), IrOpcodeValue::TypedStateValues), c"state.parameters()->opcode() == IrOpcode::kStateValues || state.parameters()->opcode() == IrOpcode::kTypedStateValues");
                check!(matches!(Node::opcode(state.locals()), IrOpcodeValue::StateValues) || matches!(Node::opcode(state.locals()), IrOpcodeValue::TypedStateValues), c"state.locals()->opcode() == IrOpcode::kStateValues || state.locals()->opcode() == IrOpcode::kTypedStateValues");
                // Checks that the state input is empty for all but kInterpretedFunction
                // frames, where it should have size one.
                let func_info = FrameStateInfo::function_info(state.frame_state_info());
                let _cmp = cmp_eq_impl_usize_2(
                    FrameStateFunctionInfo::parameter_count(func_info),
                    StateValuesAccess::size(&StateValuesAccess::new(state.parameters())),
                );
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"func_info->parameter_count() == StateValuesAccess(state.parameters()).size()"
                );
                let _cmp = cmp_eq_impl_i32_usize(
                    FrameStateFunctionInfo::local_count(func_info),
                    StateValuesAccess::size(&StateValuesAccess::new(state.locals())),
                );
                rt::check!(_cmp, v8_fatal, c"func_info->local_count() == StateValuesAccess(state.locals()).size()");
                let accumulator = state.stack();
                if matches!(FrameStateFunctionInfo::type_(func_info), FrameStateType::UnoptimizedFunction) {
                    // The accumulator (input_at(2)) cannot be StateValues.
                    // It can be TypedStateValues (to signal the type) and it can have
                    // other Node types including that of the optimized_out HeapConstant.
                    let _cmp = cmp_ne_impl_ir_opcode_value(Node::opcode(accumulator), IrOpcodeValue::StateValues);
                    rt::check!(_cmp, v8_fatal, c"accumulator->opcode() != IrOpcode::kStateValues");
                    if matches!(Node::opcode(accumulator), IrOpcodeValue::TypedStateValues) {
                        let _cmp =
                            cmp_eq_impl_i32_usize(1, StateValuesAccess::size(&StateValuesAccess::new(accumulator)));
                        rt::check!(_cmp, v8_fatal, c"1 == StateValuesAccess(accumulator).size()");
                    }
                } else {
                    check!(matches!(Node::opcode(accumulator), IrOpcodeValue::TypedStateValues) || matches!(Node::opcode(accumulator), IrOpcodeValue::StateValues), c"accumulator->opcode() == IrOpcode::kTypedStateValues || accumulator->opcode() == IrOpcode::kStateValues");
                    let _cmp = cmp_eq_impl_i32_usize(0, StateValuesAccess::size(&StateValuesAccess::new(accumulator)));
                    rt::check!(_cmp, v8_fatal, c"0 == StateValuesAccess(accumulator).size()");
                }
            }
            IrOpcodeValue::ObjectId => {
                Self::check_type_is(this, node, Type::object());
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
                Self::check_type_is(this, node, Type::machine());
            }
            IrOpcodeValue::ExitMachineGraph => {
                Self::check_value_input_is(this, node, 0, Type::machine());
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
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::JSAdd => {
                Self::check_type_is(this, node, Type::numeric_or_string());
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
                Self::check_type_is(this, node, Type::numeric());
            }
            IrOpcodeValue::ToBoolean => {
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::JSToLength => {
                Self::check_type_is(this, node, Type::range_f64(0.0, MAX_SAFE_INTEGER, (*this).zone));
            }
            IrOpcodeValue::JSToName => {
                Self::check_type_is(this, node, Type::name());
            }
            IrOpcodeValue::JSToNumber | IrOpcodeValue::JSToNumberConvertBigInt => {
                Self::check_type_is(this, node, Type::number());
            }
            IrOpcodeValue::JSToBigInt | IrOpcodeValue::JSToBigIntConvertNumber => {
                Self::check_type_is(this, node, Type::bigint());
            }
            IrOpcodeValue::JSToNumeric => {
                Self::check_type_is(this, node, Type::numeric());
            }
            IrOpcodeValue::JSToString => {
                Self::check_type_is(this, node, Type::string());
            }
            IrOpcodeValue::JSToObject => {
                Self::check_type_is(this, node, Type::receiver());
            }
            IrOpcodeValue::JSParseInt => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::any());
                Self::check_type_is(this, node, Type::number());
            }
            IrOpcodeValue::JSRegExpTest => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::string());
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::JSCreate => {
                Self::check_type_is(this, node, Type::object());
            }
            IrOpcodeValue::JSCreateArguments => {
                Self::check_type_is(this, node, Type::array_or_other_object());
            }
            IrOpcodeValue::JSCreateArray => {
                Self::check_type_is(this, node, Type::array());
            }
            IrOpcodeValue::JSCreateArrayIterator => {
                Self::check_type_is(this, node, Type::other_object());
            }
            IrOpcodeValue::JSCreateAsyncFunctionObject => {
                Self::check_type_is(this, node, Type::other_object());
            }
            IrOpcodeValue::JSCreateCollectionIterator => {
                Self::check_type_is(this, node, Type::other_object());
            }
            IrOpcodeValue::JSCreateBoundFunction => {
                Self::check_type_is(this, node, Type::bound_function());
            }
            IrOpcodeValue::JSCreateClosure => {
                Self::check_type_is(this, node, Type::function());
            }
            IrOpcodeValue::JSCreateIterResultObject => {
                Self::check_type_is(this, node, Type::other_object());
            }
            IrOpcodeValue::JSCreateStringIterator => {
                Self::check_type_is(this, node, Type::other_object());
            }
            IrOpcodeValue::JSCreateKeyValueArray => {
                Self::check_type_is(this, node, Type::array());
            }
            IrOpcodeValue::JSCreateObject => {
                Self::check_type_is(this, node, Type::other_object());
            }
            IrOpcodeValue::JSCreateStringWrapper => {
                Self::check_type_is(this, node, Type::string_wrapper());
            }
            IrOpcodeValue::JSCreatePromise => {
                Self::check_type_is(this, node, Type::other_object());
            }
            IrOpcodeValue::JSCreateTypedArray => {
                Self::check_type_is(this, node, Type::typed_array());
            }
            IrOpcodeValue::JSCreateLiteralArray => {
                Self::check_type_is(this, node, Type::array());
            }
            IrOpcodeValue::JSCreateEmptyLiteralArray => {
                Self::check_type_is(this, node, Type::array());
            }
            IrOpcodeValue::JSCreateArrayFromIterable => {
                Self::check_type_is(this, node, Type::array());
            }
            IrOpcodeValue::JSCreateLiteralObject
            | IrOpcodeValue::JSCreateEmptyLiteralObject
            | IrOpcodeValue::JSCloneObject
            | IrOpcodeValue::JSCreateLiteralRegExp => {
                Self::check_type_is(this, node, Type::other_object());
            }
            IrOpcodeValue::JSSetPrototypeProperties => {
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::JSGetTemplateObject => {
                Self::check_type_is(this, node, Type::array());
            }
            IrOpcodeValue::JSLoadProperty => {
                Self::check_type_is(this, node, Type::any());
                check!(
                    (*PropertyAccess::feedback(property_access_of(Node::op(node)))).is_valid(),
                    c"PropertyAccessOf(node->op()).feedback().IsValid()"
                );
            }
            IrOpcodeValue::JSLoadNamed => {
                Self::check_type_is(this, node, Type::any());
            }
            IrOpcodeValue::JSLoadNamedFromSuper => {
                Self::check_type_is(this, node, Type::any());
            }
            IrOpcodeValue::JSLoadGlobal => {
                Self::check_type_is(this, node, Type::any());
                check!(
                    (*LoadGlobalParameters::feedback(load_global_parameters_of(Node::op(node)))).is_valid(),
                    c"LoadGlobalParametersOf(node->op()).feedback().IsValid()"
                );
            }
            IrOpcodeValue::JSSetKeyedProperty => {
                Self::check_not_typed(this, node);
                check!(
                    (*PropertyAccess::feedback(property_access_of(Node::op(node)))).is_valid(),
                    c"PropertyAccessOf(node->op()).feedback().IsValid()"
                );
            }
            IrOpcodeValue::JSDefineKeyedOwnProperty => {
                Self::check_not_typed(this, node);
                check!(
                    (*PropertyAccess::feedback(property_access_of(Node::op(node)))).is_valid(),
                    c"PropertyAccessOf(node->op()).feedback().IsValid()"
                );
            }
            IrOpcodeValue::JSSetNamedProperty => {
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::JSStoreGlobal => {
                Self::check_not_typed(this, node);
                check!(
                    (*StoreGlobalParameters::feedback(store_global_parameters_of(Node::op(node)))).is_valid(),
                    c"StoreGlobalParametersOf(node->op()).feedback().IsValid()"
                );
            }
            IrOpcodeValue::JSDefineNamedOwnProperty => {
                Self::check_not_typed(this, node);
                check!(
                    (*DefineNamedOwnPropertyParameters::feedback(define_named_own_property_parameters_of(Node::op(
                        node
                    ))))
                    .is_valid(),
                    c"DefineNamedOwnPropertyParametersOf(node->op()).feedback().IsValid()"
                );
            }
            IrOpcodeValue::JSGetIterator => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::any());
            }
            IrOpcodeValue::JSDefineKeyedOwnPropertyInLiteral | IrOpcodeValue::JSStoreInArrayLiteral => {
                Self::check_not_typed(this, node);
                check!(
                    (*FeedbackParameter::feedback(feedback_parameter_of(Node::op(node)))).is_valid(),
                    c"FeedbackParameterOf(node->op()).feedback().IsValid()"
                );
            }
            IrOpcodeValue::JSDeleteProperty
            | IrOpcodeValue::JSHasProperty
            | IrOpcodeValue::JSHasInPrototypeChain
            | IrOpcodeValue::JSInstanceOf
            | IrOpcodeValue::JSOrdinaryHasInstance => {
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::TypeOf => {
                Self::check_type_is(this, node, Type::internalized_string());
            }
            IrOpcodeValue::JSGetSuperConstructor => {
                // We don't check the input for Type::Function because this_function can
                // be context-allocated.
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::non_internal());
            }
            IrOpcodeValue::JSFindNonDefaultConstructorOrConstruct => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::any());
            }
            IrOpcodeValue::JSHasContextExtension => {
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::JSLoadContextNoCell | IrOpcodeValue::JSLoadContext => {
                Self::check_type_is(this, node, Type::any());
            }
            IrOpcodeValue::JSStoreContextNoCell | IrOpcodeValue::JSStoreContext => {
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::JSCreateFunctionContext
            | IrOpcodeValue::JSCreateCatchContext
            | IrOpcodeValue::JSCreateWithContext
            | IrOpcodeValue::JSCreateBlockContext => {
                Self::check_type_is(this, node, Type::other_internal());
            }
            IrOpcodeValue::JSConstructForwardVarargs
            | IrOpcodeValue::JSConstructForwardAllArgs
            | IrOpcodeValue::JSConstruct
            | IrOpcodeValue::JSConstructWithArrayLike
            | IrOpcodeValue::JSConstructWithSpread => {
                Self::check_type_is(this, node, Type::receiver());
            }
            IrOpcodeValue::JSCallForwardVarargs
            | IrOpcodeValue::JSCall
            | IrOpcodeValue::JSCallWithArrayLike
            | IrOpcodeValue::JSCallWithSpread
            | IrOpcodeValue::JSCallRuntime => {
                Self::check_type_is(this, node, Type::any());
            }
            IrOpcodeValue::JSDetachContextCell => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::any());
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::JSForInEnumerate => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::other_internal());
            }
            IrOpcodeValue::JSForInPrepare => {
                Self::check_type_is(this, node, Type::any());
            }
            IrOpcodeValue::JSForInNext => {
                Self::check_type_is(this, node, Type::union_(Type::name(), Type::undefined(), (*this).zone));
            }
            IrOpcodeValue::JSForOfNext => {
                Self::check_type_is(this, node, Type::any());
            }
            IrOpcodeValue::JSLoadMessage | IrOpcodeValue::JSStoreMessage => {}
            IrOpcodeValue::JSLoadModule => {
                Self::check_type_is(this, node, Type::any());
            }
            IrOpcodeValue::JSStoreModule => {
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::JSGetImportMeta => {
                Self::check_type_is(this, node, Type::any());
            }
            IrOpcodeValue::JSGeneratorStore => {
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::JSCreateGeneratorObject => {
                Self::check_type_is(this, node, Type::other_object());
            }
            IrOpcodeValue::JSGeneratorRestoreContinuation => {
                Self::check_type_is(this, node, Type::signed_small());
            }
            IrOpcodeValue::JSGeneratorRestoreContextNoCell => {
                Self::check_type_is(this, node, Type::any());
            }
            IrOpcodeValue::JSGeneratorRestoreRegister => {
                Self::check_type_is(this, node, Type::any());
            }
            IrOpcodeValue::JSGeneratorRestoreInputOrDebugPos => {
                Self::check_type_is(this, node, Type::any());
            }
            IrOpcodeValue::JSStackCheck | IrOpcodeValue::JSDebugger => {
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::JSAsyncFunctionAwait => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::any());
                Self::check_type_is(this, node, Type::other_object());
            }
            IrOpcodeValue::JSAsyncFunctionEnter => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::any());
                Self::check_type_is(this, node, Type::other_object());
            }
            IrOpcodeValue::JSAsyncFunctionReject => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::any());
                Self::check_type_is(this, node, Type::other_object());
            }
            IrOpcodeValue::JSAsyncFunctionResolve => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::any());
                Self::check_type_is(this, node, Type::other_object());
            }
            IrOpcodeValue::JSFulfillPromise => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::any());
                Self::check_type_is(this, node, Type::undefined());
            }
            IrOpcodeValue::JSPerformPromiseThen => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::any());
                Self::check_value_input_is(this, node, 2, Type::any());
                Self::check_value_input_is(this, node, 3, Type::any());
                Self::check_type_is(this, node, Type::receiver());
            }
            IrOpcodeValue::JSPromiseResolve => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::any());
                Self::check_type_is(this, node, Type::receiver());
            }
            IrOpcodeValue::JSRejectPromise => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::any());
                Self::check_value_input_is(this, node, 2, Type::any());
                Self::check_type_is(this, node, Type::undefined());
            }
            IrOpcodeValue::JSResolvePromise => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::any());
                Self::check_type_is(this, node, Type::undefined());
            }
            IrOpcodeValue::JSObjectIsArray => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::Comment
            | IrOpcodeValue::AbortCSADcheck
            | IrOpcodeValue::DebugBreak
            | IrOpcodeValue::Retain
            | IrOpcodeValue::RuntimeAbort => {
                Self::check_not_typed(this, node);
            }
            // Simplified operators
            // -------------------------------
            IrOpcodeValue::BooleanNot => {
                Self::check_value_input_is(this, node, 0, Type::boolean());
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::NumberEqual => {
                Self::check_value_input_is(this, node, 0, Type::number());
                Self::check_value_input_is(this, node, 1, Type::number());
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::NumberLessThan | IrOpcodeValue::NumberLessThanOrEqual => {
                Self::check_value_input_is(this, node, 0, Type::number());
                Self::check_value_input_is(this, node, 1, Type::number());
                Self::check_type_is(this, node, Type::boolean());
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
                Self::check_type_is(this, node, Type::number());
            }
            IrOpcodeValue::SpeculativeNumberEqual
            | IrOpcodeValue::SpeculativeNumberLessThan
            | IrOpcodeValue::SpeculativeNumberLessThanOrEqual => {
                Self::check_type_is(this, node, Type::boolean());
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
                Self::check_type_is(this, node, Type::bigint());
            }
            IrOpcodeValue::SpeculativeBigIntEqual
            | IrOpcodeValue::SpeculativeBigIntLessThan
            | IrOpcodeValue::SpeculativeBigIntLessThanOrEqual => {
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::SpeculativeBigIntNegate => {
                Self::check_type_is(this, node, Type::bigint());
            }
            IrOpcodeValue::SpeculativeBigIntAsIntN | IrOpcodeValue::SpeculativeBigIntAsUintN => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::bigint());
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
                Self::check_value_input_is(this, node, 0, Type::bigint());
                Self::check_value_input_is(this, node, 1, Type::bigint());
                Self::check_type_is(this, node, Type::bigint());
            }
            IrOpcodeValue::BigIntEqual | IrOpcodeValue::BigIntLessThan | IrOpcodeValue::BigIntLessThanOrEqual => {
                Self::check_value_input_is(this, node, 0, Type::bigint());
                Self::check_value_input_is(this, node, 1, Type::bigint());
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::BigIntNegate => {
                Self::check_value_input_is(this, node, 0, Type::bigint());
                Self::check_type_is(this, node, Type::bigint());
            }
            IrOpcodeValue::SpeculativeToBigInt => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::bigint());
            }
            IrOpcodeValue::NumberAdd
            | IrOpcodeValue::NumberSubtract
            | IrOpcodeValue::NumberMultiply
            | IrOpcodeValue::NumberDivide => {
                Self::check_value_input_is(this, node, 0, Type::number());
                Self::check_value_input_is(this, node, 1, Type::number());
                Self::check_type_is(this, node, Type::number());
            }
            IrOpcodeValue::NumberModulus => {
                Self::check_value_input_is(this, node, 0, Type::number());
                Self::check_value_input_is(this, node, 1, Type::number());
                Self::check_type_is(this, node, Type::number());
            }
            IrOpcodeValue::NumberBitwiseOr | IrOpcodeValue::NumberBitwiseXor | IrOpcodeValue::NumberBitwiseAnd => {
                Self::check_value_input_is(this, node, 0, Type::signed32());
                Self::check_value_input_is(this, node, 1, Type::signed32());
                Self::check_type_is(this, node, Type::signed32());
            }
            IrOpcodeValue::SpeculativeNumberBitwiseOr
            | IrOpcodeValue::SpeculativeNumberBitwiseXor
            | IrOpcodeValue::SpeculativeNumberBitwiseAnd => {
                Self::check_type_is(this, node, Type::signed32());
            }
            IrOpcodeValue::NumberShiftLeft | IrOpcodeValue::NumberShiftRight => {
                Self::check_value_input_is(this, node, 0, Type::signed32());
                Self::check_value_input_is(this, node, 1, Type::unsigned32());
                Self::check_type_is(this, node, Type::signed32());
            }
            IrOpcodeValue::SpeculativeNumberShiftLeft | IrOpcodeValue::SpeculativeNumberShiftRight => {
                Self::check_type_is(this, node, Type::signed32());
            }
            IrOpcodeValue::NumberShiftRightLogical => {
                Self::check_value_input_is(this, node, 0, Type::unsigned32());
                Self::check_value_input_is(this, node, 1, Type::unsigned32());
                Self::check_type_is(this, node, Type::unsigned32());
            }
            IrOpcodeValue::SpeculativeNumberShiftRightLogical => {
                Self::check_type_is(this, node, Type::unsigned32());
            }
            IrOpcodeValue::NumberImul => {
                Self::check_value_input_is(this, node, 0, Type::unsigned32());
                Self::check_value_input_is(this, node, 1, Type::unsigned32());
                Self::check_type_is(this, node, Type::signed32());
            }
            IrOpcodeValue::NumberClz32 => {
                Self::check_value_input_is(this, node, 0, Type::unsigned32());
                Self::check_type_is(this, node, Type::unsigned32());
            }
            IrOpcodeValue::NumberAtan2
            | IrOpcodeValue::NumberMax
            | IrOpcodeValue::NumberMin
            | IrOpcodeValue::NumberPow => {
                Self::check_value_input_is(this, node, 0, Type::number());
                Self::check_value_input_is(this, node, 1, Type::number());
                Self::check_type_is(this, node, Type::number());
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
                Self::check_value_input_is(this, node, 0, Type::number());
                Self::check_type_is(this, node, Type::number());
            }
            IrOpcodeValue::NumberToBoolean => {
                Self::check_value_input_is(this, node, 0, Type::number());
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::NumberToInt32 => {
                Self::check_value_input_is(this, node, 0, Type::number());
                Self::check_type_is(this, node, Type::signed32());
            }
            IrOpcodeValue::NumberToString => {
                Self::check_value_input_is(this, node, 0, Type::number());
                Self::check_type_is(this, node, Type::string());
            }
            IrOpcodeValue::NumberToUint32 | IrOpcodeValue::NumberToUint8Clamped => {
                Self::check_value_input_is(this, node, 0, Type::number());
                Self::check_type_is(this, node, Type::unsigned32());
            }
            IrOpcodeValue::Integral32OrMinusZeroToBigInt => {
                Self::check_value_input_is(this, node, 0, Type::integral32_or_minus_zero());
                Self::check_type_is(this, node, Type::bigint());
            }
            IrOpcodeValue::Unsigned32Divide => {
                Self::check_value_input_is(this, node, 0, Type::unsigned32());
                Self::check_value_input_is(this, node, 1, Type::unsigned32());
                Self::check_type_is(this, node, Type::unsigned32());
            }
            IrOpcodeValue::SpeculativeToNumber => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::number());
            }
            IrOpcodeValue::PlainPrimitiveToNumber => {
                Self::check_value_input_is(this, node, 0, Type::plain_primitive());
                Self::check_type_is(this, node, Type::number());
            }
            IrOpcodeValue::PlainPrimitiveToWord32 => {
                Self::check_value_input_is(this, node, 0, Type::plain_primitive());
                Self::check_type_is(this, node, Type::integral32());
            }
            IrOpcodeValue::PlainPrimitiveToFloat64 => {
                Self::check_value_input_is(this, node, 0, Type::plain_primitive());
                Self::check_type_is(this, node, Type::number());
            }
            IrOpcodeValue::StringConcat => {
                Self::check_value_input_is(this, node, 0, (*TypeCache::get()).string_length_type);
                Self::check_value_input_is(this, node, 1, Type::string());
                Self::check_value_input_is(this, node, 2, Type::string());
                Self::check_type_is(this, node, Type::string());
            }
            IrOpcodeValue::StringEqual | IrOpcodeValue::StringLessThan | IrOpcodeValue::StringLessThanOrEqual => {
                Self::check_value_input_is(this, node, 0, Type::string());
                Self::check_value_input_is(this, node, 1, Type::string());
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::StringOrOddballStrictEqual => {
                Self::check_value_input_is(this, node, 0, Type::string_or_oddball());
                Self::check_value_input_is(this, node, 1, Type::string_or_oddball());
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::StringToNumber => {
                Self::check_value_input_is(this, node, 0, Type::string());
                Self::check_type_is(this, node, Type::number());
            }
            IrOpcodeValue::StringCharCodeAt => {
                Self::check_value_input_is(this, node, 0, Type::string());
                Self::check_value_input_is(this, node, 1, Type::unsigned32());
                Self::check_type_is(this, node, Type::unsigned_small());
            }
            IrOpcodeValue::StringCodePointAt => {
                Self::check_value_input_is(this, node, 0, Type::string());
                Self::check_value_input_is(this, node, 1, Type::unsigned32());
                Self::check_type_is(this, node, Type::unsigned_small());
            }
            IrOpcodeValue::StringFromSingleCharCode => {
                Self::check_value_input_is(this, node, 0, Type::number());
                Self::check_type_is(this, node, Type::string());
            }
            IrOpcodeValue::StringFromSingleCodePoint => {
                Self::check_value_input_is(this, node, 0, Type::number());
                Self::check_type_is(this, node, Type::string());
            }
            IrOpcodeValue::StringFromCodePointAt => {
                Self::check_value_input_is(this, node, 0, Type::string());
                Self::check_value_input_is(this, node, 1, Type::unsigned32());
                Self::check_type_is(this, node, Type::string());
            }
            IrOpcodeValue::StringIndexOf => {
                Self::check_value_input_is(this, node, 0, Type::string());
                Self::check_value_input_is(this, node, 1, Type::string());
                Self::check_value_input_is(this, node, 2, Type::signed_small());
                Self::check_type_is(this, node, Type::signed_small());
            }
            IrOpcodeValue::StringLength => {
                Self::check_value_input_is(this, node, 0, Type::string());
                Self::check_type_is(this, node, (*TypeCache::get()).string_length_type);
            }
            IrOpcodeValue::StringWrapperLength => {
                Self::check_value_input_is(this, node, 0, Type::string_wrapper());
                Self::check_type_is(this, node, (*TypeCache::get()).string_length_type);
            }
            IrOpcodeValue::TypedArrayLength => {
                Self::check_value_input_is(this, node, 0, Type::typed_array());
                Self::check_type_is(this, node, (*TypeCache::get()).js_typed_array_length_type);
            }
            IrOpcodeValue::StringToLowerCaseIntl | IrOpcodeValue::StringToUpperCaseIntl => {
                Self::check_value_input_is(this, node, 0, Type::string());
                Self::check_type_is(this, node, Type::string());
            }
            IrOpcodeValue::StringLocaleCompareIntl => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::any());
                Self::check_value_input_is(this, node, 2, Type::any());
                Self::check_value_input_is(this, node, 3, Type::any());
                Self::check_type_is(this, node, Type::number());
            }
            IrOpcodeValue::StringSubstring => {
                Self::check_value_input_is(this, node, 0, Type::string());
                Self::check_value_input_is(this, node, 1, Type::signed_small());
                Self::check_value_input_is(this, node, 2, Type::signed_small());
                Self::check_type_is(this, node, Type::string());
            }
            IrOpcodeValue::ReferenceEqual => {
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::SameValue | IrOpcodeValue::SameValueNumbersOnly => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::any());
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::NumberSameValue => {
                Self::check_value_input_is(this, node, 0, Type::number());
                Self::check_value_input_is(this, node, 1, Type::number());
                Self::check_type_is(this, node, Type::boolean());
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
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::NumberIsFloat64Hole => {
                Self::check_value_input_is(this, node, 0, Type::number_or_undefined_or_hole());
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::NumberIsFinite | IrOpcodeValue::NumberIsMinusZero | IrOpcodeValue::NumberIsNaN => {
                Self::check_value_input_is(this, node, 0, Type::number());
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::ObjectIsFiniteNumber => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::NumberIsInteger => {
                Self::check_value_input_is(this, node, 0, Type::number());
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::ObjectIsSafeInteger => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::NumberIsSafeInteger => {
                Self::check_value_input_is(this, node, 0, Type::number());
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::ObjectIsInteger => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::FindOrderedHashMapEntry => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::signed_small());
            }
            IrOpcodeValue::FindOrderedHashMapEntryForInt32Key => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::signed32());
                Self::check_type_is(this, node, Type::signed_small());
            }
            IrOpcodeValue::FindOrderedHashSetEntry => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::signed_small());
            }
            IrOpcodeValue::WeakCollectionGet => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::any());
                Self::check_type_is(this, node, Type::any());
            }
            IrOpcodeValue::ArgumentsLength | IrOpcodeValue::RestLength => {
                Self::check_type_is(this, node, (*TypeCache::get()).arguments_length_type);
            }
            IrOpcodeValue::NewDoubleElements | IrOpcodeValue::NewSmiOrObjectElements => {
                Self::check_value_input_is(
                    this,
                    node,
                    0,
                    Type::range_f64(0.0, FixedArray::MAX_LENGTH as f64, (*this).zone),
                );
                Self::check_type_is(this, node, Type::other_internal());
            }
            IrOpcodeValue::NewArgumentsElements => {
                Self::check_value_input_is(
                    this,
                    node,
                    0,
                    Type::range_f64(0.0, FixedArray::MAX_LENGTH as f64, (*this).zone),
                );
                Self::check_type_is(this, node, Type::other_internal());
            }
            IrOpcodeValue::NewConsString => {
                Self::check_value_input_is(this, node, 0, (*TypeCache::get()).string_length_type);
                Self::check_value_input_is(this, node, 1, Type::string());
                Self::check_value_input_is(this, node, 2, Type::string());
                Self::check_type_is(this, node, Type::string());
            }
            IrOpcodeValue::Allocate => {
                Self::check_value_input_is(this, node, 0, Type::plain_number());
            }
            IrOpcodeValue::AllocateRaw => {
                // check_value_input_is(node, 0, Type::plain_number());
            }
            IrOpcodeValue::EnsureWritableFastElements => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::internal());
                Self::check_type_is(this, node, Type::internal());
            }
            IrOpcodeValue::MaybeGrowFastElements => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::internal());
                Self::check_value_input_is(this, node, 2, Type::unsigned31());
                Self::check_value_input_is(this, node, 3, Type::unsigned31());
                Self::check_type_is(this, node, Type::internal());
            }
            IrOpcodeValue::TransitionElementsKind => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::TransitionElementsKindOrCheckMap => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_not_typed(this, node);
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
                Self::check_value_input_is(this, node, 0, Type::bigint());
                Self::check_type_is(this, node, Type::bigint());
            }
            IrOpcodeValue::ChangeInt64ToBigInt => {
                Self::check_value_input_is(this, node, 0, Type::signed_bigint64());
                Self::check_type_is(this, node, Type::signed_bigint64());
            }
            IrOpcodeValue::ChangeUint64ToBigInt => {
                Self::check_value_input_is(this, node, 0, Type::unsigned_bigint64());
                Self::check_type_is(this, node, Type::unsigned_bigint64());
            }
            IrOpcodeValue::TruncateTaggedToBit | IrOpcodeValue::TruncateTaggedPointerToBit => {}
            IrOpcodeValue::CheckBounds => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, (*TypeCache::get()).positive_safe_integer);
                Self::check_type_is(this, node, (*TypeCache::get()).positive_safe_integer);
            }
            IrOpcodeValue::CheckClosure => {
                // Any -> Function
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::function());
            }
            IrOpcodeValue::CheckHeapObject => {
                Self::check_value_input_is(this, node, 0, Type::any());
            }
            IrOpcodeValue::CheckIf => {
                Self::check_value_input_is(this, node, 0, Type::boolean());
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::CheckInternalizedString => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::internalized_string());
            }
            IrOpcodeValue::CheckMaps => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::CheckHomomorphic => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::CompareMaps => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::boolean());
            }
            IrOpcodeValue::CheckNumber => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::number());
            }
            IrOpcodeValue::CheckNumberOrUndefined => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::number_or_undefined());
            }
            IrOpcodeValue::CheckNumberFitsInt32 => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::signed32());
            }
            IrOpcodeValue::CheckReceiver => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::receiver());
            }
            IrOpcodeValue::CheckReceiverOrNullOrUndefined => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::receiver_or_null_or_undefined());
            }
            IrOpcodeValue::CheckSmi => {
                Self::check_value_input_is(this, node, 0, Type::any());
            }
            IrOpcodeValue::CheckString => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::string());
            }
            IrOpcodeValue::CheckStringOrStringWrapper => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::string_or_string_wrapper());
            }
            IrOpcodeValue::CheckStringOrOddball => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::string_or_oddball());
            }
            IrOpcodeValue::CheckSymbol => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::symbol());
            }
            IrOpcodeValue::ConvertReceiver => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::any());
                Self::check_value_input_is(this, node, 2, Type::any());
                Self::check_type_is(this, node, Type::receiver());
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
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::number());
            }
            IrOpcodeValue::CheckFloat64Hole => {
                Self::check_value_input_is(this, node, 0, Type::number_or_undefined_or_hole());
                Self::check_type_is(this, node, Type::number_or_undefined());
            }
            IrOpcodeValue::ChangeFloat64HoleToTagged => {
                Self::check_value_input_is(this, node, 0, Type::number_or_hole());
                Self::check_type_is(this, node, Type::number_or_undefined());
            }
            IrOpcodeValue::ChangeFloat64OrUndefinedOrHoleToTagged => {
                Self::check_value_input_is(this, node, 0, Type::number_or_undefined_or_hole());
                Self::check_type_is(this, node, Type::number_or_undefined_or_hole());
            }
            IrOpcodeValue::CheckNotTaggedHole => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::non_internal());
            }
            IrOpcodeValue::ConvertTaggedHoleToUndefined => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::non_internal());
            }
            IrOpcodeValue::CheckEqualsInternalizedString => {
                Self::check_value_input_is(this, node, 0, Type::internalized_string());
                Self::check_value_input_is(this, node, 1, Type::any());
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::CheckEqualsSymbol => {
                Self::check_value_input_is(this, node, 0, Type::symbol());
                Self::check_value_input_is(this, node, 1, Type::any());
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::LoadFieldByIndex => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::signed_small());
                Self::check_type_is(this, node, Type::non_internal());
            }
            IrOpcodeValue::LoadDictionaryField => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_value_input_is(this, node, 1, Type::any());
                Self::check_value_input_is(this, node, 2, Type::any());
                Self::check_value_input_is(this, node, 3, Type::any());
                Self::check_type_is(this, node, Type::non_internal());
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
                Self::check_value_input_is(this, node, 0, Type::receiver());
            }
            IrOpcodeValue::LoadTypedElement => {}
            IrOpcodeValue::LoadDataViewElement => {}
            IrOpcodeValue::StoreField | IrOpcodeValue::StoreMessage => {
                // (Object, fieldtype) -> _|_
                // TODO(rossberg): activate once machine ops are typed.
                // check_value_input_is(node, 0, Type::Object());
                // check_value_input_is(node, 1, field_access_of(node->op()).type));
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::StoreElement => {
                // (Object, elementtype) -> _|_
                // TODO(rossberg): activate once machine ops are typed.
                // check_value_input_is(node, 0, Type::Object());
                // check_value_input_is(node, 1, element_access_of(node->op()).type));
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::StoreToObject | IrOpcodeValue::InitializeImmutableInObject => {
                // TODO(gsps): Can we check some types here?
            }
            IrOpcodeValue::TransitionAndStoreElement => {
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::TransitionAndStoreNumberElement => {
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::TransitionAndStoreNonNumberElement => {
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::StoreSignedSmallElement => {
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::StoreTypedElement => {
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::StoreDataViewElement => {
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::NumberSilenceNaN => {
                Self::check_value_input_is(this, node, 0, Type::number_or_undefined());
                Self::check_type_is(this, node, Type::number_or_undefined());
            }
            IrOpcodeValue::MapGuard => {
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::TypeGuard => {
                Self::check_type_is(this, node, type_guard_type_of(Node::op(node)));
            }
            IrOpcodeValue::DateNow => {
                check_eq!(0, value_count, c"0 == value_count");
                Self::check_type_is(this, node, Type::number());
            }
            IrOpcodeValue::CheckBigInt => {
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_type_is(this, node, Type::bigint());
            }
            IrOpcodeValue::CheckedBigIntToBigInt64 => {
                Self::check_value_input_is(this, node, 0, Type::bigint());
                Self::check_type_is(this, node, Type::signed_bigint64());
            }
            IrOpcodeValue::FastApiCall => {
                check_ge!(value_count, 1, c"value_count >= 1");
                Self::check_value_input_is(this, node, 0, Type::any()); // receiver
            }
            IrOpcodeValue::GetContinuationPreservedEmbedderData => {
                check_eq!(value_count, 0, c"value_count == 0");
                check_eq!(effect_count, 1, c"effect_count == 1");
                Self::check_type_is(this, node, Type::any());
            }
            IrOpcodeValue::SetContinuationPreservedEmbedderData => {
                check_eq!(value_count, 1, c"value_count == 1");
                check_eq!(effect_count, 1, c"effect_count == 1");
                Self::check_value_input_is(this, node, 0, Type::any());
                Self::check_not_typed(this, node);
            }
            IrOpcodeValue::SLVerifierHint => {
                // sl_verifier_hint is internal to SimplifiedLowering and should never be
                // seen by the verifier.
                unreachable!();
            }
            IrOpcodeValue::JSWasmCall => {
                check_ge!(value_count, 3, c"value_count >= 3");
                Self::check_type_is(this, node, Type::any());
                Self::check_value_input_is(this, node, 0, Type::any()); // callee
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
        graph: *mut TFGraph,
        typing: VerifierTyping,
        check_inputs: CheckInputs,
        code_type: VerifierCodeType,
    ) {
        check_not_null!(TFGraph::start(graph), c"(graph->start()) != nullptr");
        check_not_null!(TFGraph::end(graph), c"(graph->end()) != nullptr");
        rt::object!(zone = Zone::construct(Zone::allocator(TFGraph::zone(graph)), c"Run".as_ptr()));
        let mut visitor = VerifierVisitor::new(zone, typing, check_inputs, code_type);
        rt::local!(all = AllNodes::construct(zone, graph, true));
        for node in
            rt::values(NodeVector::begin_mut(&raw mut (*all).reachable), NodeVector::end_mut(&raw mut (*all).reachable))
        {
            VerifierVisitor::check(&raw mut visitor, node, all);
        }
        // Check the uniqueness of projections.
        for proj in
            rt::values(NodeVector::begin_mut(&raw mut (*all).reachable), NodeVector::end_mut(&raw mut (*all).reachable))
        {
            if !matches!(Node::opcode(proj), IrOpcodeValue::Projection) {
                continue;
            }
            let node = Node::input_at(proj, 0);
            let range = Node::uses(node);
            let mut begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let other = begin.deref();
                if AllNodes::is_live(all, other)
                    && other != proj
                    && matches!(Node::opcode(other), IrOpcodeValue::Projection)
                    && Node::input_at(other, 0) == node
                    && projection_index_of(Node::op(other)) == projection_index_of(Node::op(proj))
                {
                    v8_fatal(
                        c"Node #%d:%s has duplicate projections #%d and #%d".as_ptr(),
                        rt::va!(Node::id(node), Operator::mnemonic(Node::op(node)), Node::id(proj), Node::id(other)),
                    );
                }
                UsesConstIterator::inc(&raw mut begin);
            }
        }
    }
}

// -----------------------------------------------------------------------------

pub unsafe fn has_dominating_def(
    schedule: *mut Schedule,
    node: *mut Node,
    container: *mut BasicBlock,
    use_block: *mut BasicBlock,
    mut use_pos: i32,
) -> bool {
    let mut block = use_block;
    loop {
        while use_pos >= 0 {
            if BasicBlock::node_at(block, use_pos as usize) == node {
                return true;
            }
            use_pos -= 1;
        }
        block = BasicBlock::dominator(block);
        if block.is_null() {
            break;
        }
        use_pos = (BasicBlock::node_count(block) as i32).wrapping_sub(1);
        if node == BasicBlock::control_input(block) {
            return true;
        }
    }
    false
}

pub unsafe fn dominates(schedule: *mut Schedule, dominator: *mut Node, dominatee: *mut Node) -> bool {
    let dom = Schedule::block(schedule, dominator);
    let mut sub = Schedule::block(schedule, dominatee);
    while !sub.is_null() {
        if sub == dom {
            return true;
        }
        sub = BasicBlock::dominator(sub);
    }
    false
}

pub unsafe fn check_inputs_dominate(
    schedule: *mut Schedule,
    block: *mut BasicBlock,
    node: *mut Node,
    mut use_pos: i32,
) {
    let mut j = Operator::value_input_count(Node::op(node)).wrapping_sub(1);
    while j >= 0 {
        let mut use_block = block;
        if matches!(Node::opcode(node), IrOpcodeValue::Phi) {
            use_block = BasicBlock::predecessor_at(use_block, j as usize);
            use_pos = (BasicBlock::node_count(use_block) as i32).wrapping_sub(1);
        }
        let input = Node::input_at(node, j);
        if !has_dominating_def(schedule, Node::input_at(node, j), block, use_block, use_pos) {
            v8_fatal(
                c"Node #%d:%s in B%d is not dominated by input@%d #%d:%s".as_ptr(),
                rt::va!(
                    Node::id(node),
                    Operator::mnemonic(Node::op(node)),
                    BasicBlock::rpo_number(block),
                    j,
                    Node::id(input),
                    Operator::mnemonic(Node::op(input))
                ),
            );
        }
        j -= 1;
    }
    // Ensure that nodes are dominated by their control inputs;
    // End is an exception, as unreachable blocks resulting from kMerge
    // are not in the RPO.
    if Operator::control_input_count(Node::op(node)) == 1 && !matches!(Node::opcode(node), IrOpcodeValue::End) {
        let ctl = NodeProperties::get_control_input(node, 0);
        if !dominates(schedule, ctl, node) {
            v8_fatal(
                c"Node #%d:%s in B%d is not dominated by control input #%d:%s".as_ptr(),
                rt::va!(
                    Node::id(node),
                    Operator::mnemonic(Node::op(node)),
                    BasicBlock::rpo_number(block),
                    Node::id(ctl),
                    Operator::mnemonic(Node::op(ctl))
                ),
            );
        }
    }
}

impl ScheduleVerifier {
    pub unsafe fn run(schedule: *mut Schedule) {
        let count = Schedule::basic_block_count(schedule);
        rt::object!(tmp_zone = Zone::construct(Zone::allocator(Schedule::zone(schedule)), c"Run".as_ptr()));
        let zone = tmp_zone;
        let start = Schedule::start(schedule);
        let rpo_order = Schedule::rpo_order_mut(schedule);
        // Verify the RPO order contains only blocks from this schedule.
        check_ge_2!(count, BasicBlockVector::size(rpo_order), c"count >= rpo_order->size()");
        let mut b = BasicBlockVector::begin_mut(rpo_order);
        while b != BasicBlockVector::end_mut(rpo_order) {
            let _cmp = cmp_eq_impl_ptr_8::<BasicBlock>(*b, Schedule::get_block_by_id(schedule, BasicBlock::id(*b)));
            rt::check!(_cmp, v8_fatal, c"(*b) == schedule->GetBlockById((*b)->id())");
            // All predecessors and successors should be in rpo and in this schedule.
            let range = BasicBlock::predecessors_mut(*b);
            for at_1 in rt::each(BasicBlockVector::begin_mut(range), BasicBlockVector::end_mut(range)) {
                let predecessor = *at_1 as *const BasicBlock;
                check_ge!(BasicBlock::rpo_number(predecessor), 0, c"predecessor->rpo_number() >= 0");
                let _cmp = cmp_eq_impl_ptr_9::<BasicBlock>(
                    predecessor,
                    Schedule::get_block_by_id(schedule, BasicBlock::id(predecessor)),
                );
                rt::check!(_cmp, v8_fatal, c"predecessor == schedule->GetBlockById(predecessor->id())");
            }
            let range_2 = BasicBlock::successors_mut(*b);
            for at_2 in rt::each(BasicBlockVector::begin_mut(range_2), BasicBlockVector::end_mut(range_2)) {
                let successor = *at_2 as *const BasicBlock;
                check_ge!(BasicBlock::rpo_number(successor), 0, c"successor->rpo_number() >= 0");
                let _cmp = cmp_eq_impl_ptr_9::<BasicBlock>(
                    successor,
                    Schedule::get_block_by_id(schedule, BasicBlock::id(successor)),
                );
                rt::check!(_cmp, v8_fatal, c"successor == schedule->GetBlockById(successor->id())");
            }
            b = b.add(1);
        }
        // Verify RPO numbers of blocks.
        // Start should be first.
        let _cmp = cmp_eq_impl_ptr_8::<BasicBlock>(start, *BasicBlockVector::at_mut(rpo_order, 0));
        rt::check!(_cmp, v8_fatal, c"start == rpo_order->at(0)");
        for b in 0..BasicBlockVector::size(rpo_order) {
            let block = *BasicBlockVector::at_mut(rpo_order, b);
            check_eq!(b as i32, BasicBlock::rpo_number(block), c"static_cast<int>(b) == block->rpo_number()");
            let dom = BasicBlock::dominator(block);
            if b == 0 {
                // All blocks except start should have a dominator.
                check_null!(dom, c"(dom) == nullptr");
            } else {
                // Check that the immediate dominator appears somewhere before the block.
                check_not_null!(dom, c"(dom) != nullptr");
                check_lt!(
                    BasicBlock::rpo_number(dom),
                    BasicBlock::rpo_number(block),
                    c"dom->rpo_number() < block->rpo_number()"
                );
            }
        }
        // Verify that all blocks reachable from start are in the RPO.
        rt::local!(marked = BitVector::construct_with_length(count as i32, zone));
        {
            rt::scoped!(ZoneQueue<*mut BasicBlock>, queue = ZoneQueue::<*mut BasicBlock>::new(zone));
            queue::<*mut BasicBlock, ZoneDeque<*mut BasicBlock>>::push_copy(&raw mut queue.base, &raw const start);
            BitVector::add(marked, BasicBlock::id(start).to_int());
            while !queue::<*mut BasicBlock, ZoneDeque<*mut BasicBlock>>::empty(&raw const queue.base) {
                let block = *queue::<*mut BasicBlock, ZoneDeque<*mut BasicBlock>>::front(&raw mut queue.base);
                queue::<*mut BasicBlock, ZoneDeque<*mut BasicBlock>>::pop::<64>(&raw mut queue.base);
                let mut s: usize = 0;
                while s < BasicBlock::successor_count(block) {
                    let succ = BasicBlock::successor_at(block, s);
                    if !BitVector::contains(marked, BasicBlock::id(succ).to_int()) {
                        BitVector::add(marked, BasicBlock::id(succ).to_int());
                        queue::<*mut BasicBlock, ZoneDeque<*mut BasicBlock>>::push_copy(
                            &raw mut queue.base,
                            &raw const succ,
                        );
                    }
                    s += 1;
                }
            }
        }
        // Verify marked blocks are in the RPO.
        for i in 0..count as i32 {
            let block = Schedule::get_block_by_id(schedule, BasicBlockId::from_int(i));
            if BitVector::contains(marked, i) {
                check_ge!(BasicBlock::rpo_number(block), 0, c"block->rpo_number() >= 0");
                let _cmp = cmp_eq_impl_ptr_8::<BasicBlock>(
                    block,
                    *BasicBlockVector::at_mut(rpo_order, BasicBlock::rpo_number(block) as usize),
                );
                rt::check!(_cmp, v8_fatal, c"block == rpo_order->at(block->rpo_number())");
            }
        }
        // Verify RPO blocks are marked.
        for b in 0..BasicBlockVector::size(rpo_order) {
            check!(
                BitVector::contains(marked, BasicBlock::id(*BasicBlockVector::at_mut(rpo_order, b)).to_int()),
                c"marked.Contains(rpo_order->at(b)->id().ToInt())"
            );
        }
        {
            // Verify the dominance relation.
            let mut dominators = ZoneVector::<*mut BitVector>::new(zone);
            ZoneVector::<*mut BitVector>::resize_with_value(
                &raw mut dominators,
                count,
                &std::ptr::null_mut::<BitVector>(),
            );
            // Compute a set of all the nodes that dominate a given node by using
            // a forward fixpoint. O(n^2).
            rt::scoped!(ZoneQueue<*mut BasicBlock>, queue = ZoneQueue::<*mut BasicBlock>::new(zone));
            queue::<*mut BasicBlock, ZoneDeque<*mut BasicBlock>>::push_copy(&raw mut queue.base, &raw const start);
            *ZoneVector::<*mut BitVector>::index_mut(&raw mut dominators, BasicBlock::id(start).to_size()) =
                Zone::make_bit_vector(zone, count as i32, zone);
            while !queue::<*mut BasicBlock, ZoneDeque<*mut BasicBlock>>::empty(&raw const queue.base) {
                let block = *queue::<*mut BasicBlock, ZoneDeque<*mut BasicBlock>>::front(&raw mut queue.base);
                queue::<*mut BasicBlock, ZoneDeque<*mut BasicBlock>>::pop::<64>(&raw mut queue.base);
                let block_doms =
                    *ZoneVector::<*mut BitVector>::index_mut(&raw mut dominators, BasicBlock::id(block).to_size());
                let idom = BasicBlock::dominator(block);
                if !idom.is_null() && !BitVector::contains(block_doms, BasicBlock::id(idom).to_int()) {
                    v8_fatal(
                        c"Block B%d is not dominated by B%d".as_ptr(),
                        rt::va!(BasicBlock::rpo_number(block), BasicBlock::rpo_number(idom)),
                    );
                }
                let mut s: usize = 0;
                while s < BasicBlock::successor_count(block) {
                    let succ = BasicBlock::successor_at(block, s);
                    let mut succ_doms =
                        *ZoneVector::<*mut BitVector>::index_mut(&raw mut dominators, BasicBlock::id(succ).to_size());
                    if succ_doms.is_null() {
                        // First time visiting the node. S.doms = B U B.doms
                        succ_doms = Zone::make_bit_vector(zone, count as i32, zone);
                        BitVector::copy_from(succ_doms, block_doms);
                        BitVector::add(succ_doms, BasicBlock::id(block).to_int());
                        *ZoneVector::<*mut BitVector>::index_mut(&raw mut dominators, BasicBlock::id(succ).to_size()) =
                            succ_doms;
                        queue::<*mut BasicBlock, ZoneDeque<*mut BasicBlock>>::push_copy(
                            &raw mut queue.base,
                            &raw const succ,
                        );
                    } else {
                        // Nth time visiting the successor. S.doms = S.doms ^ (B U B.doms)
                        let had = BitVector::contains(succ_doms, BasicBlock::id(block).to_int());
                        if had {
                            BitVector::remove(succ_doms, BasicBlock::id(block).to_int());
                        }
                        if BitVector::intersect_is_changed(succ_doms, block_doms) {
                            queue::<*mut BasicBlock, ZoneDeque<*mut BasicBlock>>::push_copy(
                                &raw mut queue.base,
                                &raw const succ,
                            );
                        }
                        if had {
                            BitVector::add(succ_doms, BasicBlock::id(block).to_int());
                        }
                    }
                    s += 1;
                }
            }
            // Verify the immediateness of dominators.
            let mut b = BasicBlockVector::begin_mut(rpo_order);
            while b != BasicBlockVector::end_mut(rpo_order) {
                'next: {
                    let block = *b;
                    let idom = BasicBlock::dominator(block);
                    if idom.is_null() {
                        break 'next;
                    }
                    let block_doms =
                        *ZoneVector::<*mut BitVector>::index_mut(&raw mut dominators, BasicBlock::id(block).to_size());
                    let mut begin = BitVector::begin(block_doms);
                    let end = BitVector::end(block_doms);
                    while !IteratorBase::eq(&raw const begin.base, &raw const end.base) {
                        let id = IteratorBase::deref(&raw const begin.base);
                        let dom = Schedule::get_block_by_id(schedule, BasicBlockId::from_int(id));
                        if dom != idom
                            && !BitVector::contains(
                                *ZoneVector::<*mut BitVector>::index_mut(
                                    &raw mut dominators,
                                    BasicBlock::id(idom).to_size(),
                                ),
                                BasicBlock::id(dom).to_int(),
                            )
                        {
                            v8_fatal(
                                c"Block B%d is not immediately dominated by B%d".as_ptr(),
                                rt::va!(BasicBlock::rpo_number(block), BasicBlock::rpo_number(idom)),
                            );
                        }
                        BitVectorIterator::inc(&raw mut begin);
                    }
                }
                b = b.add(1);
            }
        }
        // Verify phis are placed in the block of their control input.
        let mut b = BasicBlockVector::begin_mut(rpo_order);
        while b != BasicBlockVector::end_mut(rpo_order) {
            let mut i = BasicBlock::begin_mut(*b) as *const *mut Node;
            while i != BasicBlock::end_mut(*b) as *const *mut Node {
                'next: {
                    let phi = *i;
                    if !matches!(Node::opcode(phi), IrOpcodeValue::Phi) {
                        break 'next;
                    }
                    // TODO(titzer): Nasty special case. Phis from RawMachineAssembler
                    // schedules don't have control inputs.
                    if Node::input_count(phi) > Operator::value_input_count(Node::op(phi)) {
                        let control = NodeProperties::get_control_input(phi, 0);
                        check!(
                            matches!(Node::opcode(control), IrOpcodeValue::Merge)
                                || matches!(Node::opcode(control), IrOpcodeValue::Loop),
                            c"control->opcode() == IrOpcode::kMerge || control->opcode() == IrOpcode::kLoop"
                        );
                        let _cmp = cmp_eq_impl_ptr_8::<BasicBlock>(*b, Schedule::block(schedule, control));
                        rt::check!(_cmp, v8_fatal, c"(*b) == schedule->block(control)");
                    }
                }
                i = i.add(1);
            }
            b = b.add(1);
        }
        // Verify that all uses are dominated by their definitions.
        let mut b = BasicBlockVector::begin_mut(rpo_order);
        while b != BasicBlockVector::end_mut(rpo_order) {
            let block = *b;
            // Check inputs to control for this block.
            let control = BasicBlock::control_input(block);
            if !control.is_null() {
                let _cmp = cmp_eq_impl_ptr_8::<BasicBlock>(block, Schedule::block(schedule, control));
                rt::check!(_cmp, v8_fatal, c"block == schedule->block(control)");
                check_inputs_dominate(schedule, block, control, (BasicBlock::node_count(block) as i32).wrapping_sub(1));
            }
            // Check inputs for all nodes in the block.
            let mut i: usize = 0;
            while i < BasicBlock::node_count(block) {
                let node = BasicBlock::node_at(block, i);
                check_inputs_dominate(schedule, block, node, (i as i32).wrapping_sub(1));
                i += 1;
            }
            b = b.add(1);
        }
    }
}
