// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/verifier.cc, src/compiler/verifier.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::queue::queue_BasicBlock_ptr_69c1;
use crate::lib::sstream::ostringstream;
use crate::lib::string::basic_string;
use crate::lib::unordered_set::unordered_set_i32;
use crate::src::base::logging::{
    CmpEQImpl_i32_usize, CmpGEImpl_usize_usize, CmpGTImpl_i32_i32, CmpLEImpl_i32_i32, CmpLTImpl_i32_i32, V8_Fatal,
    base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_T_424_904f3,
    base_CmpEQImpl_T_T_424_b1ce5, base_CmpNEImpl_T_T_425_f2b8f,
};
use crate::src::common::globals::kMaxSafeInteger;
use crate::src::compiler::all_nodes::AllNodes;
use crate::src::compiler::common_operator::{
    BranchParametersOf, FrameState, IfValueParametersOf, ParameterIndexOf, ProjectionIndexOf, SelectParametersOf,
    StartNode, TypeGuardTypeOf, branch_semantics,
};
use crate::src::compiler::frame_states::{FrameStateFunctionInfo, FrameStateInfo, frame_state_type};
use crate::src::compiler::js_operator::{
    DefineNamedOwnPropertyParameters, DefineNamedOwnPropertyParametersOf, FeedbackParameter, FeedbackParameterOf,
    LoadGlobalParameters, LoadGlobalParametersOf, PropertyAccess, PropertyAccessOf, StoreGlobalParameters,
    StoreGlobalParametersOf,
};
use crate::src::compiler::node::{Node, Node_Inputs_const_iterator, Node_UseEdges_iterator, Node_Uses_const_iterator};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::{Operator, op_shl};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::schedule::{BasicBlock, BasicBlock_Id, Schedule};
use crate::src::compiler::state_values_utils::StateValuesAccess;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::copies::base::logging::{
    CmpEQImpl_u16_usize, CmpEQImpl_usize_i32, CmpGEImpl_i32_i32, CmpNEImpl_Node_ptr_Node_ptr,
};
use crate::src::flags::flags::v8_flags;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::utils::bit_vector::{BitVector, BitVector_IteratorBase, BitVector_Iterator_};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneQueue, ZoneVector};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Verifier_Visitor {
    pub zone: *mut Zone,
    pub typing: Verifier_Typing,
    pub check_inputs: Verifier_CheckInputs,
    pub code_type: Verifier_CodeType,
}

impl Verifier_Visitor {
    #[inline]
    pub unsafe fn new(
        z: *mut Zone,
        typed: Verifier_Typing,
        check_inputs: Verifier_CheckInputs,
        code_type: Verifier_CodeType,
    ) -> Self {
        Self { zone: z, typing: typed, check_inputs, code_type }
    }

    #[inline]
    pub unsafe fn CheckNotTyped(this: *mut Self, node: *mut Node) {
        // Verification of simplified lowering sets types of many additional nodes.
        if (*v8_flags.p()).verify_simplified_lowering.to_bool() {
            return;
        }
        if NodeProperties::IsTyped(node) {
            rt::local!(str_, ostringstream);
            ostringstream::ctor(str_);
            let _str = rt::guard(str_);
            op_shl_char_traits_i8_i8_ptr(
                op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr(str_ as *mut ostream, c"TypeError: node #".as_ptr()),
                            Node::id(node),
                        ),
                        c":".as_ptr(),
                    ),
                    Node::op(node),
                ),
                c" should never have a type".as_ptr(),
            );
            {
                rt::temp!(t_1, basic_string<i8>);
                V8_Fatal(
                    c"%s".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                        ostringstream::str__const(t_1.p(), str_);
                        t_1.live()
                    })),
                )
            }
        }
    }

    #[inline]
    pub unsafe fn CheckTypeIs(this: *mut Self, node: *mut Node, type_: Type) {
        if (*this).typing == Verifier::TYPED && !Type::Is(&NodeProperties::GetType(node), type_) {
            rt::local!(str_, ostringstream);
            ostringstream::ctor(str_);
            let _str = rt::guard(str_);
            crate::src::compiler::turbofan_types::op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::compiler::turbofan_types::op_shl(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_u32(
                                        op_shl_char_traits_i8_i8_ptr(
                                            str_ as *mut ostream,
                                            c"TypeError: node #".as_ptr(),
                                        ),
                                        Node::id(node),
                                    ),
                                    c":".as_ptr(),
                                ),
                                Node::op(node),
                            ),
                            c" type ".as_ptr(),
                        ),
                        NodeProperties::GetType(node),
                    ),
                    c" is not ".as_ptr(),
                ),
                type_,
            );
            {
                rt::temp!(t_1, basic_string<i8>);
                V8_Fatal(
                    c"%s".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                        ostringstream::str__const(t_1.p(), str_);
                        t_1.live()
                    })),
                )
            }
        }
    }

    #[inline]
    pub unsafe fn CheckValueInputIs(this: *mut Self, node: *mut Node, i: i32, type_: Type) {
        let input = NodeProperties::GetValueInput(node, i);
        if (*this).typing == Verifier::TYPED && !Type::Is(&NodeProperties::GetType(input), type_) {
            rt::local!(str_, ostringstream);
            ostringstream::ctor(str_);
            let _str = rt::guard(str_);
            crate::src::compiler::turbofan_types::op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::compiler::turbofan_types::op_shl(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    crate::src::compiler::opcodes::op_shl(
                                        op_shl_char_traits_i8_i8_ptr(
                                            ostream::op_shl_i32(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    op_shl(
                                                        op_shl_char_traits_i8_i8_ptr(
                                                            ostream::op_shl_u32(
                                                                op_shl_char_traits_i8_i8_ptr(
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
                        NodeProperties::GetType(input),
                    ),
                    c" is not ".as_ptr(),
                ),
                type_,
            );
            {
                rt::temp!(t_1, basic_string<i8>);
                V8_Fatal(
                    c"%s".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                        ostringstream::str__const(t_1.p(), str_);
                        t_1.live()
                    })),
                )
            }
        }
    }

    #[inline]
    pub unsafe fn CheckOutput(this: *mut Self, node: *mut Node, use_: *mut Node, count: i32, kind: *const i8) {
        if count <= 0 {
            rt::local!(str_, ostringstream);
            ostringstream::ctor(str_);
            let _str = rt::guard(str_);
            op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u32(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl(
                                        op_shl_char_traits_i8_i8_ptr(
                                            ostream::op_shl_u32(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    str_ as *mut ostream,
                                                    c"GraphError: node #".as_ptr(),
                                                ),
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
            {
                rt::temp!(t_1, basic_string<i8>);
                V8_Fatal(
                    c"%s".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                        ostringstream::str__const(t_1.p(), str_);
                        t_1.live()
                    })),
                )
            }
        }
    }

    pub unsafe fn CheckSwitch(this: *mut Self, node: *mut Node, all: *const AllNodes) {
        // Count the number of {kIfValue} uses.
        let mut case_count: i32 = 0;
        let mut expect_default = true;
        // Data structure to check that each {kIfValue} has a unique value.
        let mut if_value_parameters = unordered_set_i32::new();
        let _if_value_parameters = rt::guard(&raw mut if_value_parameters);
        let uses = Node::uses(node);
        let mut begin_1 = uses.begin();
        let end_1 = uses.end();
        while begin_1.op_ne(end_1) {
            let use_ = begin_1.op_deref() as *const Node;
            rt::check!(AllNodes::IsLive(all, use_), V8_Fatal, c"all.IsLive(use)");
            match Node::opcode(use_) {
                IrOpcode::kIfValue => {
                    // Check if each value is unique.
                    rt::check!(
                        unordered_set_i32::emplace::<i32>(
                            &raw mut if_value_parameters,
                            &mut (*IfValueParametersOf(Node::op(use_))).value()
                        )
                        .second,
                        V8_Fatal,
                        c"if_value_parameters.emplace(IfValueParametersOf(use->op()).value()) .second"
                    );
                    case_count = case_count.wrapping_add(1);
                }
                IrOpcode::kIfDefault => {
                    // We expect exactly one {kIfDefault}.
                    rt::check!(expect_default, V8_Fatal, c"expect_default");
                    expect_default = false;
                }
                _ => {
                    V8_Fatal(
                        c"Switch #%d illegally used by #%d:%s".as_ptr(),
                        rt::va!(Node::id(node), Node::id(use_), Operator::mnemonic(Node::op(use_))),
                    );
                }
            }
            Node_Uses_const_iterator::op_inc(&raw mut begin_1);
        }
        rt::check!(!expect_default, V8_Fatal, c"!expect_default");
        // + 1 because of the one {kIfDefault}.
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(Operator::ControlOutputCount(Node::op(node)), case_count.wrapping_add(1));
        rt::check!(_cmp, V8_Fatal, c"node->op()->ControlOutputCount() == case_count + 1");
        Self::CheckNotTyped(this, node);
    }

    pub unsafe fn Check(this: *mut Self, node: *mut Node, all: *const AllNodes) {
        let value_count = Operator::ValueInputCount(Node::op(node));
        let context_count = OperatorProperties::GetContextInputCount(Node::op(node));
        let frame_state_count = OperatorProperties::GetFrameStateInputCount(Node::op(node));
        let effect_count = Operator::EffectInputCount(Node::op(node));
        let control_count = Operator::ControlInputCount(Node::op(node));
        // Verify number of inputs matches up.
        let mut input_count = value_count.wrapping_add(context_count).wrapping_add(frame_state_count);
        if (*this).check_inputs == Verifier::kAll {
            input_count = input_count.wrapping_add(effect_count.wrapping_add(control_count));
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(input_count, Node::InputCount(node));
        rt::check!(_cmp, V8_Fatal, c"input_count == node->InputCount()");
        // If this node has any effect outputs, make sure that it is
        // consumed as an effect input somewhere else.
        if Operator::EffectOutputCount(Node::op(node)) > 0 {}
        // Verify that frame state has been inserted for the nodes that need it.
        for _ in 0..frame_state_count {
            let frame_state = NodeProperties::GetFrameStateInput(node);
            // kFrameState uses Start as a sentinel.
            rt::check!(Node::opcode(frame_state) == IrOpcode::kFrameState || (Node::opcode(node) == IrOpcode::kFrameState && Node::opcode(frame_state) == IrOpcode::kStart), V8_Fatal, c"frame_state->opcode() == IrOpcode::kFrameState || (node->opcode() == IrOpcode::kFrameState && frame_state->opcode() == IrOpcode::kStart)");
        }
        // Verify all value inputs actually produce a value.
        for i in 0..value_count {
            let value = NodeProperties::GetValueInput(node, i);
            Self::CheckOutput(this, value, node, Operator::ValueOutputCount(Node::op(value)), c"value".as_ptr());
            // Verify that only parameters and projections can have input nodes with
            // multiple outputs.
            rt::check!(Node::opcode(node) == IrOpcode::kParameter || Node::opcode(node) == IrOpcode::kProjection || Operator::ValueOutputCount(Node::op(value)) <= 1, V8_Fatal, c"node->opcode() == IrOpcode::kParameter || node->opcode() == IrOpcode::kProjection || value->op()->ValueOutputCount() <= 1");
        }
        // Verify all context inputs are value nodes.
        for _ in 0..context_count {
            let context = NodeProperties::GetContextInput(node);
            Self::CheckOutput(this, context, node, Operator::ValueOutputCount(Node::op(context)), c"context".as_ptr());
        }
        if (*this).check_inputs == Verifier::kAll {
            // Verify all effect inputs actually have an effect.
            for _ in 0..effect_count {
                let effect = NodeProperties::GetEffectInput(node, 0);
                Self::CheckOutput(
                    this,
                    effect,
                    node,
                    Operator::EffectOutputCount(Node::op(effect)),
                    c"effect".as_ptr(),
                );
            }
            // Verify all control inputs are control nodes.
            for i in 0..control_count {
                let control = NodeProperties::GetControlInput(node, i);
                Self::CheckOutput(
                    this,
                    control,
                    node,
                    Operator::ControlOutputCount(Node::op(control)),
                    c"control".as_ptr(),
                );
            }
            // Verify that nodes that can throw either have both IfSuccess/IfException
            // projections as the only control uses or no projections at all.
            if !Operator::HasProperty(Node::op(node), Operator::kNoThrow) {
                let mut discovered_if_exception: *mut Node = std::ptr::null_mut::<Node>();
                let mut discovered_if_success: *mut Node = std::ptr::null_mut::<Node>();
                let mut discovered_direct_use: *mut Node = std::ptr::null_mut::<Node>();
                let mut total_number_of_control_uses: i32 = 0;
                let range_1 = Node::use_edges(node);
                let mut begin_1 = range_1.begin();
                let end_1 = range_1.end();
                while begin_1.op_ne(end_1) {
                    'next: {
                        let edge = begin_1.op_deref();
                        if !NodeProperties::IsControlEdge(edge) {
                            break 'next;
                        }
                        total_number_of_control_uses = total_number_of_control_uses.wrapping_add(1);
                        let control_use = edge.from();
                        if Node::opcode(control_use) == IrOpcode::kIfSuccess {
                            // Only one allowed.
                            rt::check!(
                                discovered_if_success.is_null(),
                                V8_Fatal,
                                c"(discovered_if_success) == nullptr"
                            );
                            discovered_if_success = control_use;
                        } else if Node::opcode(control_use) == IrOpcode::kIfException {
                            // Only one allowed.
                            rt::check!(
                                discovered_if_exception.is_null(),
                                V8_Fatal,
                                c"(discovered_if_exception) == nullptr"
                            );
                            discovered_if_exception = control_use;
                        } else {
                            discovered_direct_use = control_use;
                        }
                    }
                    Node_UseEdges_iterator::op_inc(&raw mut begin_1);
                }
                if !discovered_if_success.is_null() && discovered_if_exception.is_null() {
                    V8_Fatal(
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
                    V8_Fatal(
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
                    V8_Fatal(c"#%d:%s if followed by IfSuccess/IfException, there should be no direct control uses, but direct use #%d:%s was found".as_ptr(), rt::va!(Node::id(node), Operator::mnemonic(Node::op(node)), Node::id(discovered_direct_use), Operator::mnemonic(Node::op(discovered_direct_use))));
                }
            }
        }
        match Node::opcode(node) {
            IrOpcode::kStart => {
                // Start has no inputs.
                let _cmp = base_CmpEQImpl_T_T_424_52daf(0, input_count);
                rt::check!(_cmp, V8_Fatal, c"0 == input_count");
                // Type is a tuple.
                // TODO(rossberg): Multiple outputs are currently typed as Internal.
                Self::CheckTypeIs(this, node, Type::Internal());
                // Check that parameters are unique. We need this because the register
                // allocator gets confused when there are two identical parameters which
                // are both hard-assigned to the same register (such as the instance
                // parameter in wasm).
                let mut param_indices = unordered_set_i32::new();
                let _param_indices = rt::guard(&raw mut param_indices);
                let range_2 = Node::uses(node);
                let mut begin_2 = range_2.begin();
                let end_2 = range_2.end();
                while begin_2.op_ne(end_2) {
                    let use_ = begin_2.op_deref();
                    if AllNodes::IsLive(all, use_) && Node::opcode(use_) == IrOpcode::kParameter {
                        let index = ParameterIndexOf(Node::op(use_));
                        let _cmp = CmpEQImpl_usize_i32(
                            unordered_set_i32::count_i32_ref(&raw const param_indices, &raw const index),
                            0,
                        );
                        rt::check!(_cmp, V8_Fatal, c"param_indices.count(index) == 0");
                        unordered_set_i32::__Cr_insert_i32_ref_e32f5(&raw mut param_indices, &raw const index);
                    }
                    Node_Uses_const_iterator::op_inc(&raw mut begin_2);
                }
            }
            IrOpcode::kEnd => {
                // End has no outputs.
                let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Operator::ValueOutputCount(Node::op(node)));
                rt::check!(_cmp, V8_Fatal, c"0 == node->op()->ValueOutputCount()");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Operator::EffectOutputCount(Node::op(node)));
                rt::check!(_cmp, V8_Fatal, c"0 == node->op()->EffectOutputCount()");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Operator::ControlOutputCount(Node::op(node)));
                rt::check!(_cmp, V8_Fatal, c"0 == node->op()->ControlOutputCount()");
                // All inputs are graph terminators.
                let range_3 = Node::inputs(node);
                let mut begin_3 = range_3.begin();
                let end_3 = range_3.end();
                while begin_3.op_ne(end_3) {
                    let input = begin_3.op_deref() as *const Node;
                    rt::check!(
                        IrOpcode::IsGraphTerminator(Node::opcode(input)),
                        V8_Fatal,
                        c"IrOpcode::IsGraphTerminator(input->opcode())"
                    );
                    Node_Inputs_const_iterator::op_inc(&raw mut begin_3);
                }
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kDead => {
                // Dead is never connected to the graph.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            IrOpcode::kDeadValue => {
                Self::CheckValueInputIs(this, node, 0, Type::None_());
                let _cmp = CmpNEImpl_Node_ptr_Node_ptr(NodeProperties::GetValueInput(node, 0), node);
                rt::check!(_cmp, V8_Fatal, c"NodeProperties::GetValueInput(node, 0) != node");
                Self::CheckTypeIs(this, node, Type::None_());
            }
            IrOpcode::kUnreachable => {
                Self::CheckTypeIs(this, node, Type::None_());
                let range_4 = Node::use_edges(node);
                let mut begin_4 = range_4.begin();
                let end_4 = range_4.end();
                while begin_4.op_ne(end_4) {
                    let edge = begin_4.op_deref();
                    let use_ = edge.from();
                    if NodeProperties::IsValueEdge(edge) && AllNodes::IsLive(all, use_) {
                        // {Unreachable} nodes can only be used by {DeadValue}, because they
                        // don't actually produce a value.
                        let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kDeadValue, Node::opcode(use_));
                        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kDeadValue == use->opcode()");
                    }
                    Node_UseEdges_iterator::op_inc(&raw mut begin_4);
                }
            }
            IrOpcode::kBranch => {
                // Branch uses are IfTrue and IfFalse.
                let mut count_true: i32 = 0;
                let mut count_false: i32 = 0;
                let range_5 = Node::uses(node);
                let mut begin_5 = range_5.begin();
                let end_5 = range_5.end();
                while begin_5.op_ne(end_5) {
                    let use_ = begin_5.op_deref() as *const Node;
                    rt::check!(AllNodes::IsLive(all, use_) && (Node::opcode(use_) == IrOpcode::kIfTrue || Node::opcode(use_) == IrOpcode::kIfFalse), V8_Fatal, c"all.IsLive(use) && (use->opcode() == IrOpcode::kIfTrue || use->opcode() == IrOpcode::kIfFalse)");
                    if Node::opcode(use_) == IrOpcode::kIfTrue {
                        count_true = count_true.wrapping_add(1);
                    }
                    if Node::opcode(use_) == IrOpcode::kIfFalse {
                        count_false = count_false.wrapping_add(1);
                    }
                    Node_Uses_const_iterator::op_inc(&raw mut begin_5);
                }
                let _cmp = base_CmpEQImpl_T_T_424_52daf(1, count_true);
                rt::check!(_cmp, V8_Fatal, c"1 == count_true");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(1, count_false);
                rt::check!(_cmp, V8_Fatal, c"1 == count_false");
                match (*BranchParametersOf(Node::op(node))).semantics() {
                    branch_semantics::kJS | branch_semantics::kUnspecified => {
                        // The condition must be a Boolean.
                        Self::CheckValueInputIs(this, node, 0, Type::Boolean());
                    }
                    branch_semantics::kMachine => {
                        Self::CheckValueInputIs(this, node, 0, Type::Machine());
                    }
                    _ => {}
                }
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kIfTrue | IrOpcode::kIfFalse => {
                let control = NodeProperties::GetControlInput(node, 0);
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kBranch, Node::opcode(control));
                rt::check!(_cmp, V8_Fatal, c"IrOpcode::kBranch == control->opcode()");
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kIfSuccess => {
                // IfSuccess and IfException continuation only on throwing nodes.
                let input = NodeProperties::GetControlInput(node, 0);
                rt::check!(
                    !Operator::HasProperty(Node::op(input), Operator::kNoThrow),
                    V8_Fatal,
                    c"!input->op()->HasProperty(Operator::kNoThrow)"
                );
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kIfException => {
                // IfSuccess and IfException continuation only on throwing nodes.
                let input = NodeProperties::GetControlInput(node, 0);
                rt::check!(
                    !Operator::HasProperty(Node::op(input), Operator::kNoThrow),
                    V8_Fatal,
                    c"!input->op()->HasProperty(Operator::kNoThrow)"
                );
                Self::CheckTypeIs(this, node, Type::Any());
            }
            IrOpcode::kSwitch => {
                Self::CheckSwitch(this, node, all);
            }
            IrOpcode::kIfValue | IrOpcode::kIfDefault => {
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                    IrOpcode::kSwitch,
                    Node::opcode(NodeProperties::GetControlInput(node, 0)),
                );
                rt::check!(_cmp, V8_Fatal, c"IrOpcode::kSwitch == NodeProperties::GetControlInput(node)->opcode()");
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kLoop => {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(control_count, input_count);
                rt::check!(_cmp, V8_Fatal, c"control_count == input_count");
                Self::CheckNotTyped(this, node);
                // All loops need to be connected to a {Terminate} node to ensure they
                // stay connected to the graph end.
                let mut has_terminate = false;
                let range_6 = Node::uses(node);
                let mut begin_6 = range_6.begin();
                let end_6 = range_6.end();
                while begin_6.op_ne(end_6) {
                    let use_ = begin_6.op_deref() as *const Node;
                    if AllNodes::IsLive(all, use_) && Node::opcode(use_) == IrOpcode::kTerminate {
                        has_terminate = true;
                        break;
                    }
                    Node_Uses_const_iterator::op_inc(&raw mut begin_6);
                }
                rt::check!(has_terminate, V8_Fatal, c"has_terminate");
            }
            IrOpcode::kMerge => {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(control_count, input_count);
                rt::check!(_cmp, V8_Fatal, c"control_count == input_count");
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kDeoptimizeIf
            | IrOpcode::kDeoptimizeUnless
            | IrOpcode::kPlug
            | IrOpcode::kTrapIf
            | IrOpcode::kTrapUnless
            | IrOpcode::kAssert => {
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kDeoptimize | IrOpcode::kReturn | IrOpcode::kThrow => {
                // Deoptimize, Return and Throw uses are End.
                let range_7 = Node::uses(node);
                let mut begin_7 = range_7.begin();
                let end_7 = range_7.end();
                while begin_7.op_ne(end_7) {
                    let use_ = begin_7.op_deref() as *const Node;
                    if AllNodes::IsLive(all, use_) {
                        let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kEnd, Node::opcode(use_));
                        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kEnd == use->opcode()");
                    }
                    Node_Uses_const_iterator::op_inc(&raw mut begin_7);
                }
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kTerminate => {
                // Terminates take one loop and effect.
                let _cmp = base_CmpEQImpl_T_T_424_52daf(1, control_count);
                rt::check!(_cmp, V8_Fatal, c"1 == control_count");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(1, effect_count);
                rt::check!(_cmp, V8_Fatal, c"1 == effect_count");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(2, input_count);
                rt::check!(_cmp, V8_Fatal, c"2 == input_count");
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                    IrOpcode::kLoop,
                    Node::opcode(NodeProperties::GetControlInput(node, 0)),
                );
                rt::check!(_cmp, V8_Fatal, c"IrOpcode::kLoop == NodeProperties::GetControlInput(node)->opcode()");
                // Terminate uses are End.
                let range_8 = Node::uses(node);
                let mut begin_8 = range_8.begin();
                let end_8 = range_8.end();
                while begin_8.op_ne(end_8) {
                    let use_ = begin_8.op_deref() as *const Node;
                    if AllNodes::IsLive(all, use_) {
                        let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kEnd, Node::opcode(use_));
                        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kEnd == use->opcode()");
                    }
                    Node_Uses_const_iterator::op_inc(&raw mut begin_8);
                }
                Self::CheckNotTyped(this, node);
            }
            // Common operators
            // ----------------
            IrOpcode::kParameter => {
                // Parameters have the start node as inputs.
                let _cmp = base_CmpEQImpl_T_T_424_52daf(1, input_count);
                rt::check!(_cmp, V8_Fatal, c"1 == input_count");
                // Parameter has an input that produces enough values.
                let index = ParameterIndexOf(Node::op(node));
                let start = StartNode::new(NodeProperties::GetValueInput(node, 0));
                // Currently, parameter indices start at -1 instead of 0.
                let _cmp = CmpLEImpl_i32_i32(-1, index);
                rt::check!(_cmp, V8_Fatal, c"-1 <= index");
                let _cmp = CmpLEImpl_i32_i32(index, start.LastParameterIndex_MaybeNonStandardLayout());
                rt::check!(_cmp, V8_Fatal, c"index <= start.LastParameterIndex_MaybeNonStandardLayout()");
                Self::CheckTypeIs(this, node, Type::Any());
            }
            // TODO(turbofan): rename Word32Constant?
            IrOpcode::kInt32Constant | IrOpcode::kInt64Constant => {
                // TODO(turbofan): rename Word64Constant?
                // Constants have no inputs.
                let _cmp = base_CmpEQImpl_T_T_424_52daf(0, input_count);
                rt::check!(_cmp, V8_Fatal, c"0 == input_count");
                // Wasm numeric constants have types. However, since wasm only gets
                // verified in untyped mode, we do not need to check that the types match.
                // TODO(manoskouk): Verify the type if wasm runs in typed mode.
                if (*this).code_type != Verifier::kWasm {
                    Self::CheckTypeIs(this, node, Type::Machine());
                }
            }
            IrOpcode::kFloat32Constant | IrOpcode::kFloat64Constant => {
                // Constants have no inputs.
                let _cmp = base_CmpEQImpl_T_T_424_52daf(0, input_count);
                rt::check!(_cmp, V8_Fatal, c"0 == input_count");
                // Wasm numeric constants have types. However, since wasm only gets
                // verified in untyped mode, we do not need to check that the types match.
                // TODO(manoskouk): Verify the type if wasm runs in typed mode.
                if (*this).code_type != Verifier::kWasm {
                    Self::CheckNotTyped(this, node);
                }
            }
            IrOpcode::kTaggedIndexConstant
            | IrOpcode::kRelocatableInt32Constant
            | IrOpcode::kRelocatableInt64Constant => {
                // Constants have no inputs.
                let _cmp = base_CmpEQImpl_T_T_424_52daf(0, input_count);
                rt::check!(_cmp, V8_Fatal, c"0 == input_count");
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kNumberConstant => {
                // Constants have no inputs.
                let _cmp = base_CmpEQImpl_T_T_424_52daf(0, input_count);
                rt::check!(_cmp, V8_Fatal, c"0 == input_count");
                Self::CheckTypeIs(this, node, Type::Number());
            }
            IrOpcode::kHeapConstant | IrOpcode::kCompressedHeapConstant | IrOpcode::kTrustedHeapConstant => {
                // Constants have no inputs.
                let _cmp = base_CmpEQImpl_T_T_424_52daf(0, input_count);
                rt::check!(_cmp, V8_Fatal, c"0 == input_count");
                Self::CheckTypeIs(this, node, Type::Any());
            }
            IrOpcode::kExternalConstant | IrOpcode::kPointerConstant => {
                // Constants have no inputs.
                let _cmp = base_CmpEQImpl_T_T_424_52daf(0, input_count);
                rt::check!(_cmp, V8_Fatal, c"0 == input_count");
                Self::CheckTypeIs(this, node, Type::ExternalPointer());
            }
            IrOpcode::kOsrValue => {
                // OSR values have a value and a control input.
                let _cmp = base_CmpEQImpl_T_T_424_52daf(1, control_count);
                rt::check!(_cmp, V8_Fatal, c"1 == control_count");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(1, input_count);
                rt::check!(_cmp, V8_Fatal, c"1 == input_count");
                // Type is merged from other values in the graph and could be any.
                Self::CheckTypeIs(this, node, Type::Any());
            }
            IrOpcode::kProjection => {
                // Projection has an input that produces enough values.
                let index = ProjectionIndexOf(Node::op(node)) as i32;
                let input = NodeProperties::GetValueInput(node, 0);
                let _cmp = CmpGTImpl_i32_i32(Operator::ValueOutputCount(Node::op(input)), index);
                rt::check!(_cmp, V8_Fatal, c"input->op()->ValueOutputCount() > index");
                Self::CheckTypeIs(this, node, Type::Any());
            }
            IrOpcode::kSelect => {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(0, effect_count);
                rt::check!(_cmp, V8_Fatal, c"0 == effect_count");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(0, control_count);
                rt::check!(_cmp, V8_Fatal, c"0 == control_count");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(3, value_count);
                rt::check!(_cmp, V8_Fatal, c"3 == value_count");
                match (*SelectParametersOf(Node::op(node))).semantics() {
                    branch_semantics::kJS | branch_semantics::kUnspecified => {
                        // The condition must be a Boolean.
                        Self::CheckValueInputIs(this, node, 0, Type::Boolean());
                    }
                    branch_semantics::kMachine => {
                        Self::CheckValueInputIs(this, node, 0, Type::Machine());
                    }
                    _ => {}
                }
                Self::CheckTypeIs(this, node, Type::Any());
            }
            IrOpcode::kPhi => {
                // Phi input count matches parent control node.
                let _cmp = base_CmpEQImpl_T_T_424_52daf(0, effect_count);
                rt::check!(_cmp, V8_Fatal, c"0 == effect_count");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(1, control_count);
                rt::check!(_cmp, V8_Fatal, c"1 == control_count");
                let control = NodeProperties::GetControlInput(node, 0);
                let _cmp = base_CmpEQImpl_T_T_424_52daf(value_count, Operator::ControlInputCount(Node::op(control)));
                rt::check!(_cmp, V8_Fatal, c"value_count == control->op()->ControlInputCount()");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(input_count, 1i32.wrapping_add(value_count));
                rt::check!(_cmp, V8_Fatal, c"input_count == 1 + value_count");
                // Type must be subsumed by all input types.
                // TODO(rossberg): for now at least, narrowing does not really hold.
                // for (int i = 0; i < value_count; ++i) {
                // CHECK(type_of(ValueInput(node, i))->Is(type_of(node)));
                // }
            }
            IrOpcode::kInductionVariablePhi => {
                // This is only a temporary node for the typer.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            IrOpcode::kEffectPhi => {
                // EffectPhi input count matches parent control node.
                let _cmp = base_CmpEQImpl_T_T_424_52daf(0, value_count);
                rt::check!(_cmp, V8_Fatal, c"0 == value_count");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(1, control_count);
                rt::check!(_cmp, V8_Fatal, c"1 == control_count");
                let control = NodeProperties::GetControlInput(node, 0);
                let _cmp = base_CmpEQImpl_T_T_424_52daf(effect_count, Operator::ControlInputCount(Node::op(control)));
                rt::check!(_cmp, V8_Fatal, c"effect_count == control->op()->ControlInputCount()");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(input_count, 1i32.wrapping_add(effect_count));
                rt::check!(_cmp, V8_Fatal, c"input_count == 1 + effect_count");
                // If the control input is a Merge, then make sure that at least one of
                // its usages is non-phi.
                if Node::opcode(control) == IrOpcode::kMerge {
                    let mut non_phi_use_found = false;
                    let range_9 = Node::uses(control);
                    let mut begin_9 = range_9.begin();
                    let end_9 = range_9.end();
                    while begin_9.op_ne(end_9) {
                        let use_ = begin_9.op_deref();
                        if AllNodes::IsLive(all, use_)
                            && Node::opcode(use_) != IrOpcode::kEffectPhi
                            && Node::opcode(use_) != IrOpcode::kPhi
                        {
                            non_phi_use_found = true;
                        }
                        Node_Uses_const_iterator::op_inc(&raw mut begin_9);
                    }
                    rt::check!(non_phi_use_found, V8_Fatal, c"non_phi_use_found");
                }
            }
            IrOpcode::kLoopExit => {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(2, control_count);
                rt::check!(_cmp, V8_Fatal, c"2 == control_count");
                let loop_ = NodeProperties::GetControlInput(node, 1);
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kLoop, Node::opcode(loop_));
                rt::check!(_cmp, V8_Fatal, c"IrOpcode::kLoop == loop->opcode()");
            }
            IrOpcode::kLoopExitValue => {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(1, control_count);
                rt::check!(_cmp, V8_Fatal, c"1 == control_count");
                let loop_exit = NodeProperties::GetControlInput(node, 0);
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kLoopExit, Node::opcode(loop_exit));
                rt::check!(_cmp, V8_Fatal, c"IrOpcode::kLoopExit == loop_exit->opcode()");
            }
            IrOpcode::kLoopExitEffect => {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(1, control_count);
                rt::check!(_cmp, V8_Fatal, c"1 == control_count");
                let loop_exit = NodeProperties::GetControlInput(node, 0);
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kLoopExit, Node::opcode(loop_exit));
                rt::check!(_cmp, V8_Fatal, c"IrOpcode::kLoopExit == loop_exit->opcode()");
            }
            IrOpcode::kCheckpoint => {
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kBeginRegion => {
                // TODO(rossberg): what are the constraints on these?
            }
            IrOpcode::kFinishRegion => {
                // TODO(rossberg): what are the constraints on these?
                // Type must be subsumed by input type.
                if (*this).typing == Verifier::TYPED {
                    let val = NodeProperties::GetValueInput(node, 0);
                    rt::check!(
                        Type::Is(&NodeProperties::GetType(val), NodeProperties::GetType(node)),
                        V8_Fatal,
                        c"NodeProperties::GetType(val).Is(NodeProperties::GetType(node))"
                    );
                }
            }
            IrOpcode::kFrameState => {
                // TODO(jarin): what are the constraints on these?
                let _cmp = base_CmpEQImpl_T_T_424_52daf(5, value_count);
                rt::check!(_cmp, V8_Fatal, c"5 == value_count");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(0, control_count);
                rt::check!(_cmp, V8_Fatal, c"0 == control_count");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(0, effect_count);
                rt::check!(_cmp, V8_Fatal, c"0 == effect_count");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(6, input_count);
                rt::check!(_cmp, V8_Fatal, c"6 == input_count");
                let state = FrameState::new(node);
                rt::check!(Node::opcode(state.parameters()) == IrOpcode::kStateValues || Node::opcode(state.parameters()) == IrOpcode::kTypedStateValues, V8_Fatal, c"state.parameters()->opcode() == IrOpcode::kStateValues || state.parameters()->opcode() == IrOpcode::kTypedStateValues");
                rt::check!(Node::opcode(state.locals()) == IrOpcode::kStateValues || Node::opcode(state.locals()) == IrOpcode::kTypedStateValues, V8_Fatal, c"state.locals()->opcode() == IrOpcode::kStateValues || state.locals()->opcode() == IrOpcode::kTypedStateValues");
                // Checks that the state input is empty for all but kInterpretedFunction
                // frames, where it should have size one.
                let func_info = FrameStateInfo::function_info(state.frame_state_info());
                let _cmp = CmpEQImpl_u16_usize(
                    FrameStateFunctionInfo::parameter_count(func_info),
                    StateValuesAccess::size(&StateValuesAccess::new(state.parameters())),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"func_info->parameter_count() == StateValuesAccess(state.parameters()).size()"
                );
                let _cmp = CmpEQImpl_i32_usize(
                    FrameStateFunctionInfo::local_count(func_info),
                    StateValuesAccess::size(&StateValuesAccess::new(state.locals())),
                );
                rt::check!(_cmp, V8_Fatal, c"func_info->local_count() == StateValuesAccess(state.locals()).size()");
                let accumulator = state.stack();
                if FrameStateFunctionInfo::type_(func_info) == frame_state_type::kUnoptimizedFunction {
                    // The accumulator (InputAt(2)) cannot be kStateValues.
                    // It can be kTypedStateValues (to signal the type) and it can have
                    // other Node types including that of the optimized_out HeapConstant.
                    let _cmp = base_CmpNEImpl_T_T_425_f2b8f(Node::opcode(accumulator), IrOpcode::kStateValues);
                    rt::check!(_cmp, V8_Fatal, c"accumulator->opcode() != IrOpcode::kStateValues");
                    if Node::opcode(accumulator) == IrOpcode::kTypedStateValues {
                        let _cmp =
                            CmpEQImpl_i32_usize(1, StateValuesAccess::size(&StateValuesAccess::new(accumulator)));
                        rt::check!(_cmp, V8_Fatal, c"1 == StateValuesAccess(accumulator).size()");
                    }
                } else {
                    rt::check!(Node::opcode(accumulator) == IrOpcode::kTypedStateValues || Node::opcode(accumulator) == IrOpcode::kStateValues, V8_Fatal, c"accumulator->opcode() == IrOpcode::kTypedStateValues || accumulator->opcode() == IrOpcode::kStateValues");
                    let _cmp = CmpEQImpl_i32_usize(0, StateValuesAccess::size(&StateValuesAccess::new(accumulator)));
                    rt::check!(_cmp, V8_Fatal, c"0 == StateValuesAccess(accumulator).size()");
                }
            }
            IrOpcode::kObjectId => {
                Self::CheckTypeIs(this, node, Type::Object());
            }
            IrOpcode::kStateValues
            | IrOpcode::kTypedStateValues
            | IrOpcode::kArgumentsElementsState
            | IrOpcode::kArgumentsLengthState
            | IrOpcode::kObjectState
            | IrOpcode::kTypedObjectState => {
                // TODO(jarin): what are the constraints on these?
            }
            IrOpcode::kCall => {
                // TODO(rossberg): what are the constraints on these?
            }
            IrOpcode::kTailCall => {
                // TODO(bmeurer): what are the constraints on these?
            }
            IrOpcode::kEnterMachineGraph => {
                Self::CheckTypeIs(this, node, Type::Machine());
            }
            IrOpcode::kExitMachineGraph => {
                Self::CheckValueInputIs(this, node, 0, Type::Machine());
            }
            IrOpcode::kLoadTrustedPointer => {
                // TODO(manoskouk): what are the constraints here?
            }
            // JavaScript operators
            // --------------------
            IrOpcode::kJSEqual
            | IrOpcode::kJSStrictEqual
            | IrOpcode::kJSLessThan
            | IrOpcode::kJSGreaterThan
            | IrOpcode::kJSLessThanOrEqual
            | IrOpcode::kJSGreaterThanOrEqual => {
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kJSAdd => {
                Self::CheckTypeIs(this, node, Type::NumericOrString());
            }
            IrOpcode::kJSBitwiseOr
            | IrOpcode::kJSBitwiseXor
            | IrOpcode::kJSBitwiseAnd
            | IrOpcode::kJSShiftLeft
            | IrOpcode::kJSShiftRight
            | IrOpcode::kJSShiftRightLogical
            | IrOpcode::kJSSubtract
            | IrOpcode::kJSMultiply
            | IrOpcode::kJSDivide
            | IrOpcode::kJSModulus
            | IrOpcode::kJSExponentiate
            | IrOpcode::kJSBitwiseNot
            | IrOpcode::kJSDecrement
            | IrOpcode::kJSIncrement
            | IrOpcode::kJSNegate => {
                Self::CheckTypeIs(this, node, Type::Numeric());
            }
            IrOpcode::kToBoolean => {
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kJSToLength => {
                Self::CheckTypeIs(this, node, Type::Range_f64(0.0, kMaxSafeInteger, (*this).zone));
            }
            IrOpcode::kJSToName => {
                Self::CheckTypeIs(this, node, Type::Name());
            }
            IrOpcode::kJSToNumber | IrOpcode::kJSToNumberConvertBigInt => {
                Self::CheckTypeIs(this, node, Type::Number());
            }
            IrOpcode::kJSToBigInt | IrOpcode::kJSToBigIntConvertNumber => {
                Self::CheckTypeIs(this, node, Type::BigInt());
            }
            IrOpcode::kJSToNumeric => {
                Self::CheckTypeIs(this, node, Type::Numeric());
            }
            IrOpcode::kJSToString => {
                Self::CheckTypeIs(this, node, Type::String_());
            }
            IrOpcode::kJSToObject => {
                Self::CheckTypeIs(this, node, Type::Receiver());
            }
            IrOpcode::kJSParseInt => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::Any());
                Self::CheckTypeIs(this, node, Type::Number());
            }
            IrOpcode::kJSRegExpTest => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::String_());
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kJSCreate => {
                Self::CheckTypeIs(this, node, Type::Object());
            }
            IrOpcode::kJSCreateArguments => {
                Self::CheckTypeIs(this, node, Type::ArrayOrOtherObject());
            }
            IrOpcode::kJSCreateArray => {
                Self::CheckTypeIs(this, node, Type::Array());
            }
            IrOpcode::kJSCreateArrayIterator => {
                Self::CheckTypeIs(this, node, Type::OtherObject());
            }
            IrOpcode::kJSCreateAsyncFunctionObject => {
                Self::CheckTypeIs(this, node, Type::OtherObject());
            }
            IrOpcode::kJSCreateCollectionIterator => {
                Self::CheckTypeIs(this, node, Type::OtherObject());
            }
            IrOpcode::kJSCreateBoundFunction => {
                Self::CheckTypeIs(this, node, Type::BoundFunction());
            }
            IrOpcode::kJSCreateClosure => {
                Self::CheckTypeIs(this, node, Type::Function());
            }
            IrOpcode::kJSCreateIterResultObject => {
                Self::CheckTypeIs(this, node, Type::OtherObject());
            }
            IrOpcode::kJSCreateStringIterator => {
                Self::CheckTypeIs(this, node, Type::OtherObject());
            }
            IrOpcode::kJSCreateKeyValueArray => {
                Self::CheckTypeIs(this, node, Type::Array());
            }
            IrOpcode::kJSCreateObject => {
                Self::CheckTypeIs(this, node, Type::OtherObject());
            }
            IrOpcode::kJSCreateStringWrapper => {
                Self::CheckTypeIs(this, node, Type::StringWrapper());
            }
            IrOpcode::kJSCreatePromise => {
                Self::CheckTypeIs(this, node, Type::OtherObject());
            }
            IrOpcode::kJSCreateTypedArray => {
                Self::CheckTypeIs(this, node, Type::TypedArray());
            }
            IrOpcode::kJSCreateLiteralArray => {
                Self::CheckTypeIs(this, node, Type::Array());
            }
            IrOpcode::kJSCreateEmptyLiteralArray => {
                Self::CheckTypeIs(this, node, Type::Array());
            }
            IrOpcode::kJSCreateArrayFromIterable => {
                Self::CheckTypeIs(this, node, Type::Array());
            }
            IrOpcode::kJSCreateLiteralObject
            | IrOpcode::kJSCreateEmptyLiteralObject
            | IrOpcode::kJSCloneObject
            | IrOpcode::kJSCreateLiteralRegExp => {
                Self::CheckTypeIs(this, node, Type::OtherObject());
            }
            IrOpcode::kJSSetPrototypeProperties => {
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kJSGetTemplateObject => {
                Self::CheckTypeIs(this, node, Type::Array());
            }
            IrOpcode::kJSLoadProperty => {
                Self::CheckTypeIs(this, node, Type::Any());
                rt::check!(
                    (*PropertyAccess::feedback(PropertyAccessOf(Node::op(node)))).IsValid(),
                    V8_Fatal,
                    c"PropertyAccessOf(node->op()).feedback().IsValid()"
                );
            }
            IrOpcode::kJSLoadNamed => {
                Self::CheckTypeIs(this, node, Type::Any());
            }
            IrOpcode::kJSLoadNamedFromSuper => {
                Self::CheckTypeIs(this, node, Type::Any());
            }
            IrOpcode::kJSLoadGlobal => {
                Self::CheckTypeIs(this, node, Type::Any());
                rt::check!(
                    (*LoadGlobalParameters::feedback(LoadGlobalParametersOf(Node::op(node)))).IsValid(),
                    V8_Fatal,
                    c"LoadGlobalParametersOf(node->op()).feedback().IsValid()"
                );
            }
            IrOpcode::kJSSetKeyedProperty => {
                Self::CheckNotTyped(this, node);
                rt::check!(
                    (*PropertyAccess::feedback(PropertyAccessOf(Node::op(node)))).IsValid(),
                    V8_Fatal,
                    c"PropertyAccessOf(node->op()).feedback().IsValid()"
                );
            }
            IrOpcode::kJSDefineKeyedOwnProperty => {
                Self::CheckNotTyped(this, node);
                rt::check!(
                    (*PropertyAccess::feedback(PropertyAccessOf(Node::op(node)))).IsValid(),
                    V8_Fatal,
                    c"PropertyAccessOf(node->op()).feedback().IsValid()"
                );
            }
            IrOpcode::kJSSetNamedProperty => {
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kJSStoreGlobal => {
                Self::CheckNotTyped(this, node);
                rt::check!(
                    (*StoreGlobalParameters::feedback(StoreGlobalParametersOf(Node::op(node)))).IsValid(),
                    V8_Fatal,
                    c"StoreGlobalParametersOf(node->op()).feedback().IsValid()"
                );
            }
            IrOpcode::kJSDefineNamedOwnProperty => {
                Self::CheckNotTyped(this, node);
                rt::check!(
                    (*DefineNamedOwnPropertyParameters::feedback(DefineNamedOwnPropertyParametersOf(Node::op(node))))
                        .IsValid(),
                    V8_Fatal,
                    c"DefineNamedOwnPropertyParametersOf(node->op()).feedback().IsValid()"
                );
            }
            IrOpcode::kJSGetIterator => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::Any());
            }
            IrOpcode::kJSDefineKeyedOwnPropertyInLiteral | IrOpcode::kJSStoreInArrayLiteral => {
                Self::CheckNotTyped(this, node);
                rt::check!(
                    (*FeedbackParameter::feedback(FeedbackParameterOf(Node::op(node)))).IsValid(),
                    V8_Fatal,
                    c"FeedbackParameterOf(node->op()).feedback().IsValid()"
                );
            }
            IrOpcode::kJSDeleteProperty
            | IrOpcode::kJSHasProperty
            | IrOpcode::kJSHasInPrototypeChain
            | IrOpcode::kJSInstanceOf
            | IrOpcode::kJSOrdinaryHasInstance => {
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kTypeOf => {
                Self::CheckTypeIs(this, node, Type::InternalizedString());
            }
            IrOpcode::kJSGetSuperConstructor => {
                // We don't check the input for Type::Function because this_function can
                // be context-allocated.
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::NonInternal());
            }
            IrOpcode::kJSFindNonDefaultConstructorOrConstruct => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::Any());
            }
            IrOpcode::kJSHasContextExtension => {
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kJSLoadContextNoCell | IrOpcode::kJSLoadContext => {
                Self::CheckTypeIs(this, node, Type::Any());
            }
            IrOpcode::kJSStoreContextNoCell | IrOpcode::kJSStoreContext => {
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kJSCreateFunctionContext
            | IrOpcode::kJSCreateCatchContext
            | IrOpcode::kJSCreateWithContext
            | IrOpcode::kJSCreateBlockContext => {
                Self::CheckTypeIs(this, node, Type::OtherInternal());
            }
            IrOpcode::kJSConstructForwardVarargs
            | IrOpcode::kJSConstructForwardAllArgs
            | IrOpcode::kJSConstruct
            | IrOpcode::kJSConstructWithArrayLike
            | IrOpcode::kJSConstructWithSpread => {
                Self::CheckTypeIs(this, node, Type::Receiver());
            }
            IrOpcode::kJSCallForwardVarargs
            | IrOpcode::kJSCall
            | IrOpcode::kJSCallWithArrayLike
            | IrOpcode::kJSCallWithSpread
            | IrOpcode::kJSCallRuntime => {
                Self::CheckTypeIs(this, node, Type::Any());
            }
            IrOpcode::kJSDetachContextCell => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::Any());
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kJSForInEnumerate => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::OtherInternal());
            }
            IrOpcode::kJSForInPrepare => {
                Self::CheckTypeIs(this, node, Type::Any());
            }
            IrOpcode::kJSForInNext => {
                Self::CheckTypeIs(this, node, Type::Union(Type::Name(), Type::Undefined(), (*this).zone));
            }
            IrOpcode::kJSForOfNext => {
                Self::CheckTypeIs(this, node, Type::Any());
            }
            IrOpcode::kJSLoadMessage | IrOpcode::kJSStoreMessage => {}
            IrOpcode::kJSLoadModule => {
                Self::CheckTypeIs(this, node, Type::Any());
            }
            IrOpcode::kJSStoreModule => {
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kJSGetImportMeta => {
                Self::CheckTypeIs(this, node, Type::Any());
            }
            IrOpcode::kJSGeneratorStore => {
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kJSCreateGeneratorObject => {
                Self::CheckTypeIs(this, node, Type::OtherObject());
            }
            IrOpcode::kJSGeneratorRestoreContinuation => {
                Self::CheckTypeIs(this, node, Type::SignedSmall());
            }
            IrOpcode::kJSGeneratorRestoreContextNoCell => {
                Self::CheckTypeIs(this, node, Type::Any());
            }
            IrOpcode::kJSGeneratorRestoreRegister => {
                Self::CheckTypeIs(this, node, Type::Any());
            }
            IrOpcode::kJSGeneratorRestoreInputOrDebugPos => {
                Self::CheckTypeIs(this, node, Type::Any());
            }
            IrOpcode::kJSStackCheck | IrOpcode::kJSDebugger => {
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kJSAsyncFunctionAwait => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::Any());
                Self::CheckTypeIs(this, node, Type::OtherObject());
            }
            IrOpcode::kJSAsyncFunctionEnter => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::Any());
                Self::CheckTypeIs(this, node, Type::OtherObject());
            }
            IrOpcode::kJSAsyncFunctionReject => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::Any());
                Self::CheckTypeIs(this, node, Type::OtherObject());
            }
            IrOpcode::kJSAsyncFunctionResolve => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::Any());
                Self::CheckTypeIs(this, node, Type::OtherObject());
            }
            IrOpcode::kJSFulfillPromise => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::Any());
                Self::CheckTypeIs(this, node, Type::Undefined());
            }
            IrOpcode::kJSPerformPromiseThen => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::Any());
                Self::CheckValueInputIs(this, node, 2, Type::Any());
                Self::CheckValueInputIs(this, node, 3, Type::Any());
                Self::CheckTypeIs(this, node, Type::Receiver());
            }
            IrOpcode::kJSPromiseResolve => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::Any());
                Self::CheckTypeIs(this, node, Type::Receiver());
            }
            IrOpcode::kJSRejectPromise => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::Any());
                Self::CheckValueInputIs(this, node, 2, Type::Any());
                Self::CheckTypeIs(this, node, Type::Undefined());
            }
            IrOpcode::kJSResolvePromise => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::Any());
                Self::CheckTypeIs(this, node, Type::Undefined());
            }
            IrOpcode::kJSObjectIsArray => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kComment
            | IrOpcode::kAbortCSADcheck
            | IrOpcode::kDebugBreak
            | IrOpcode::kRetain
            | IrOpcode::kRuntimeAbort => {
                Self::CheckNotTyped(this, node);
            }
            // Simplified operators
            // -------------------------------
            IrOpcode::kBooleanNot => {
                Self::CheckValueInputIs(this, node, 0, Type::Boolean());
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kNumberEqual => {
                Self::CheckValueInputIs(this, node, 0, Type::Number());
                Self::CheckValueInputIs(this, node, 1, Type::Number());
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kNumberLessThan | IrOpcode::kNumberLessThanOrEqual => {
                Self::CheckValueInputIs(this, node, 0, Type::Number());
                Self::CheckValueInputIs(this, node, 1, Type::Number());
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kSpeculativeAdditiveSafeIntegerAdd
            | IrOpcode::kSpeculativeAdditiveSafeIntegerSubtract
            | IrOpcode::kSpeculativeSmallIntegerAdd
            | IrOpcode::kSpeculativeSmallIntegerSubtract
            | IrOpcode::kSpeculativeNumberAdd
            | IrOpcode::kSpeculativeNumberSubtract
            | IrOpcode::kSpeculativeNumberMultiply
            | IrOpcode::kSpeculativeNumberPow
            | IrOpcode::kSpeculativeNumberDivide
            | IrOpcode::kSpeculativeNumberModulus => {
                Self::CheckTypeIs(this, node, Type::Number());
            }
            IrOpcode::kSpeculativeNumberEqual
            | IrOpcode::kSpeculativeNumberLessThan
            | IrOpcode::kSpeculativeNumberLessThanOrEqual => {
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kSpeculativeBigIntAdd
            | IrOpcode::kSpeculativeBigIntSubtract
            | IrOpcode::kSpeculativeBigIntMultiply
            | IrOpcode::kSpeculativeBigIntDivide
            | IrOpcode::kSpeculativeBigIntModulus
            | IrOpcode::kSpeculativeBigIntBitwiseAnd
            | IrOpcode::kSpeculativeBigIntBitwiseOr
            | IrOpcode::kSpeculativeBigIntBitwiseXor
            | IrOpcode::kSpeculativeBigIntShiftLeft
            | IrOpcode::kSpeculativeBigIntShiftRight => {
                Self::CheckTypeIs(this, node, Type::BigInt());
            }
            IrOpcode::kSpeculativeBigIntEqual
            | IrOpcode::kSpeculativeBigIntLessThan
            | IrOpcode::kSpeculativeBigIntLessThanOrEqual => {
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kSpeculativeBigIntNegate => {
                Self::CheckTypeIs(this, node, Type::BigInt());
            }
            IrOpcode::kSpeculativeBigIntAsIntN | IrOpcode::kSpeculativeBigIntAsUintN => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::BigInt());
            }
            IrOpcode::kBigIntAdd
            | IrOpcode::kBigIntSubtract
            | IrOpcode::kBigIntMultiply
            | IrOpcode::kBigIntDivide
            | IrOpcode::kBigIntModulus
            | IrOpcode::kBigIntBitwiseAnd
            | IrOpcode::kBigIntBitwiseOr
            | IrOpcode::kBigIntBitwiseXor
            | IrOpcode::kBigIntShiftLeft
            | IrOpcode::kBigIntShiftRight => {
                Self::CheckValueInputIs(this, node, 0, Type::BigInt());
                Self::CheckValueInputIs(this, node, 1, Type::BigInt());
                Self::CheckTypeIs(this, node, Type::BigInt());
            }
            IrOpcode::kBigIntEqual | IrOpcode::kBigIntLessThan | IrOpcode::kBigIntLessThanOrEqual => {
                Self::CheckValueInputIs(this, node, 0, Type::BigInt());
                Self::CheckValueInputIs(this, node, 1, Type::BigInt());
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kBigIntNegate => {
                Self::CheckValueInputIs(this, node, 0, Type::BigInt());
                Self::CheckTypeIs(this, node, Type::BigInt());
            }
            IrOpcode::kSpeculativeToBigInt => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::BigInt());
            }
            IrOpcode::kNumberAdd | IrOpcode::kNumberSubtract | IrOpcode::kNumberMultiply | IrOpcode::kNumberDivide => {
                Self::CheckValueInputIs(this, node, 0, Type::Number());
                Self::CheckValueInputIs(this, node, 1, Type::Number());
                Self::CheckTypeIs(this, node, Type::Number());
            }
            IrOpcode::kNumberModulus => {
                Self::CheckValueInputIs(this, node, 0, Type::Number());
                Self::CheckValueInputIs(this, node, 1, Type::Number());
                Self::CheckTypeIs(this, node, Type::Number());
            }
            IrOpcode::kNumberBitwiseOr | IrOpcode::kNumberBitwiseXor | IrOpcode::kNumberBitwiseAnd => {
                Self::CheckValueInputIs(this, node, 0, Type::Signed32());
                Self::CheckValueInputIs(this, node, 1, Type::Signed32());
                Self::CheckTypeIs(this, node, Type::Signed32());
            }
            IrOpcode::kSpeculativeNumberBitwiseOr
            | IrOpcode::kSpeculativeNumberBitwiseXor
            | IrOpcode::kSpeculativeNumberBitwiseAnd => {
                Self::CheckTypeIs(this, node, Type::Signed32());
            }
            IrOpcode::kNumberShiftLeft | IrOpcode::kNumberShiftRight => {
                Self::CheckValueInputIs(this, node, 0, Type::Signed32());
                Self::CheckValueInputIs(this, node, 1, Type::Unsigned32());
                Self::CheckTypeIs(this, node, Type::Signed32());
            }
            IrOpcode::kSpeculativeNumberShiftLeft | IrOpcode::kSpeculativeNumberShiftRight => {
                Self::CheckTypeIs(this, node, Type::Signed32());
            }
            IrOpcode::kNumberShiftRightLogical => {
                Self::CheckValueInputIs(this, node, 0, Type::Unsigned32());
                Self::CheckValueInputIs(this, node, 1, Type::Unsigned32());
                Self::CheckTypeIs(this, node, Type::Unsigned32());
            }
            IrOpcode::kSpeculativeNumberShiftRightLogical => {
                Self::CheckTypeIs(this, node, Type::Unsigned32());
            }
            IrOpcode::kNumberImul => {
                Self::CheckValueInputIs(this, node, 0, Type::Unsigned32());
                Self::CheckValueInputIs(this, node, 1, Type::Unsigned32());
                Self::CheckTypeIs(this, node, Type::Signed32());
            }
            IrOpcode::kNumberClz32 => {
                Self::CheckValueInputIs(this, node, 0, Type::Unsigned32());
                Self::CheckTypeIs(this, node, Type::Unsigned32());
            }
            IrOpcode::kNumberAtan2 | IrOpcode::kNumberMax | IrOpcode::kNumberMin | IrOpcode::kNumberPow => {
                Self::CheckValueInputIs(this, node, 0, Type::Number());
                Self::CheckValueInputIs(this, node, 1, Type::Number());
                Self::CheckTypeIs(this, node, Type::Number());
            }
            IrOpcode::kNumberAbs
            | IrOpcode::kNumberCeil
            | IrOpcode::kNumberFloor
            | IrOpcode::kNumberFround
            | IrOpcode::kNumberAcos
            | IrOpcode::kNumberAcosh
            | IrOpcode::kNumberAsin
            | IrOpcode::kNumberAsinh
            | IrOpcode::kNumberAtan
            | IrOpcode::kNumberAtanh
            | IrOpcode::kNumberCos
            | IrOpcode::kNumberCosh
            | IrOpcode::kNumberExp
            | IrOpcode::kNumberExpm1
            | IrOpcode::kNumberLog
            | IrOpcode::kNumberLog1p
            | IrOpcode::kNumberLog2
            | IrOpcode::kNumberLog10
            | IrOpcode::kNumberCbrt
            | IrOpcode::kNumberRound
            | IrOpcode::kNumberSign
            | IrOpcode::kNumberSin
            | IrOpcode::kNumberSinh
            | IrOpcode::kNumberSqrt
            | IrOpcode::kNumberTan
            | IrOpcode::kNumberTanh
            | IrOpcode::kNumberTrunc => {
                Self::CheckValueInputIs(this, node, 0, Type::Number());
                Self::CheckTypeIs(this, node, Type::Number());
            }
            IrOpcode::kNumberToBoolean => {
                Self::CheckValueInputIs(this, node, 0, Type::Number());
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kNumberToInt32 => {
                Self::CheckValueInputIs(this, node, 0, Type::Number());
                Self::CheckTypeIs(this, node, Type::Signed32());
            }
            IrOpcode::kNumberToString => {
                Self::CheckValueInputIs(this, node, 0, Type::Number());
                Self::CheckTypeIs(this, node, Type::String_());
            }
            IrOpcode::kNumberToUint32 | IrOpcode::kNumberToUint8Clamped => {
                Self::CheckValueInputIs(this, node, 0, Type::Number());
                Self::CheckTypeIs(this, node, Type::Unsigned32());
            }
            IrOpcode::kIntegral32OrMinusZeroToBigInt => {
                Self::CheckValueInputIs(this, node, 0, Type::Integral32OrMinusZero());
                Self::CheckTypeIs(this, node, Type::BigInt());
            }
            IrOpcode::kUnsigned32Divide => {
                Self::CheckValueInputIs(this, node, 0, Type::Unsigned32());
                Self::CheckValueInputIs(this, node, 1, Type::Unsigned32());
                Self::CheckTypeIs(this, node, Type::Unsigned32());
            }
            IrOpcode::kSpeculativeToNumber => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::Number());
            }
            IrOpcode::kPlainPrimitiveToNumber => {
                Self::CheckValueInputIs(this, node, 0, Type::PlainPrimitive());
                Self::CheckTypeIs(this, node, Type::Number());
            }
            IrOpcode::kPlainPrimitiveToWord32 => {
                Self::CheckValueInputIs(this, node, 0, Type::PlainPrimitive());
                Self::CheckTypeIs(this, node, Type::Integral32());
            }
            IrOpcode::kPlainPrimitiveToFloat64 => {
                Self::CheckValueInputIs(this, node, 0, Type::PlainPrimitive());
                Self::CheckTypeIs(this, node, Type::Number());
            }
            IrOpcode::kStringConcat => {
                Self::CheckValueInputIs(this, node, 0, (*TypeCache::Get()).kStringLengthType);
                Self::CheckValueInputIs(this, node, 1, Type::String_());
                Self::CheckValueInputIs(this, node, 2, Type::String_());
                Self::CheckTypeIs(this, node, Type::String_());
            }
            IrOpcode::kStringEqual | IrOpcode::kStringLessThan | IrOpcode::kStringLessThanOrEqual => {
                Self::CheckValueInputIs(this, node, 0, Type::String_());
                Self::CheckValueInputIs(this, node, 1, Type::String_());
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kStringOrOddballStrictEqual => {
                Self::CheckValueInputIs(this, node, 0, Type::StringOrOddball());
                Self::CheckValueInputIs(this, node, 1, Type::StringOrOddball());
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kStringToNumber => {
                Self::CheckValueInputIs(this, node, 0, Type::String_());
                Self::CheckTypeIs(this, node, Type::Number());
            }
            IrOpcode::kStringCharCodeAt => {
                Self::CheckValueInputIs(this, node, 0, Type::String_());
                Self::CheckValueInputIs(this, node, 1, Type::Unsigned32());
                Self::CheckTypeIs(this, node, Type::UnsignedSmall());
            }
            IrOpcode::kStringCodePointAt => {
                Self::CheckValueInputIs(this, node, 0, Type::String_());
                Self::CheckValueInputIs(this, node, 1, Type::Unsigned32());
                Self::CheckTypeIs(this, node, Type::UnsignedSmall());
            }
            IrOpcode::kStringFromSingleCharCode => {
                Self::CheckValueInputIs(this, node, 0, Type::Number());
                Self::CheckTypeIs(this, node, Type::String_());
            }
            IrOpcode::kStringFromSingleCodePoint => {
                Self::CheckValueInputIs(this, node, 0, Type::Number());
                Self::CheckTypeIs(this, node, Type::String_());
            }
            IrOpcode::kStringFromCodePointAt => {
                Self::CheckValueInputIs(this, node, 0, Type::String_());
                Self::CheckValueInputIs(this, node, 1, Type::Unsigned32());
                Self::CheckTypeIs(this, node, Type::String_());
            }
            IrOpcode::kStringIndexOf => {
                Self::CheckValueInputIs(this, node, 0, Type::String_());
                Self::CheckValueInputIs(this, node, 1, Type::String_());
                Self::CheckValueInputIs(this, node, 2, Type::SignedSmall());
                Self::CheckTypeIs(this, node, Type::SignedSmall());
            }
            IrOpcode::kStringLength => {
                Self::CheckValueInputIs(this, node, 0, Type::String_());
                Self::CheckTypeIs(this, node, (*TypeCache::Get()).kStringLengthType);
            }
            IrOpcode::kStringWrapperLength => {
                Self::CheckValueInputIs(this, node, 0, Type::StringWrapper());
                Self::CheckTypeIs(this, node, (*TypeCache::Get()).kStringLengthType);
            }
            IrOpcode::kTypedArrayLength => {
                Self::CheckValueInputIs(this, node, 0, Type::TypedArray());
                Self::CheckTypeIs(this, node, (*TypeCache::Get()).kJSTypedArrayLengthType);
            }
            IrOpcode::kStringToLowerCaseIntl | IrOpcode::kStringToUpperCaseIntl => {
                Self::CheckValueInputIs(this, node, 0, Type::String_());
                Self::CheckTypeIs(this, node, Type::String_());
            }
            IrOpcode::kStringLocaleCompareIntl => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::Any());
                Self::CheckValueInputIs(this, node, 2, Type::Any());
                Self::CheckValueInputIs(this, node, 3, Type::Any());
                Self::CheckTypeIs(this, node, Type::Number());
            }
            IrOpcode::kStringSubstring => {
                Self::CheckValueInputIs(this, node, 0, Type::String_());
                Self::CheckValueInputIs(this, node, 1, Type::SignedSmall());
                Self::CheckValueInputIs(this, node, 2, Type::SignedSmall());
                Self::CheckTypeIs(this, node, Type::String_());
            }
            IrOpcode::kReferenceEqual => {
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kSameValue | IrOpcode::kSameValueNumbersOnly => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::Any());
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kNumberSameValue => {
                Self::CheckValueInputIs(this, node, 0, Type::Number());
                Self::CheckValueInputIs(this, node, 1, Type::Number());
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kObjectIsArrayBufferView
            | IrOpcode::kObjectIsBigInt
            | IrOpcode::kObjectIsCallable
            | IrOpcode::kObjectIsConstructor
            | IrOpcode::kObjectIsDetectableCallable
            | IrOpcode::kObjectIsMinusZero
            | IrOpcode::kObjectIsNaN
            | IrOpcode::kObjectIsNonCallable
            | IrOpcode::kObjectIsNumber
            | IrOpcode::kObjectIsReceiver
            | IrOpcode::kObjectIsSmi
            | IrOpcode::kObjectIsString
            | IrOpcode::kObjectIsSymbol
            | IrOpcode::kObjectIsUndetectable => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kNumberIsFloat64Hole => {
                Self::CheckValueInputIs(this, node, 0, Type::NumberOrUndefinedOrHole());
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kNumberIsFinite | IrOpcode::kNumberIsMinusZero | IrOpcode::kNumberIsNaN => {
                Self::CheckValueInputIs(this, node, 0, Type::Number());
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kObjectIsFiniteNumber => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kNumberIsInteger => {
                Self::CheckValueInputIs(this, node, 0, Type::Number());
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kObjectIsSafeInteger => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kNumberIsSafeInteger => {
                Self::CheckValueInputIs(this, node, 0, Type::Number());
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kObjectIsInteger => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kFindOrderedHashMapEntry => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::SignedSmall());
            }
            IrOpcode::kFindOrderedHashMapEntryForInt32Key => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::Signed32());
                Self::CheckTypeIs(this, node, Type::SignedSmall());
            }
            IrOpcode::kFindOrderedHashSetEntry => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::SignedSmall());
            }
            IrOpcode::kWeakCollectionGet => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::Any());
                Self::CheckTypeIs(this, node, Type::Any());
            }
            IrOpcode::kArgumentsLength | IrOpcode::kRestLength => {
                Self::CheckTypeIs(this, node, (*TypeCache::Get()).kArgumentsLengthType);
            }
            IrOpcode::kNewDoubleElements | IrOpcode::kNewSmiOrObjectElements => {
                Self::CheckValueInputIs(
                    this,
                    node,
                    0,
                    Type::Range_f64(0.0, FixedArray::kMaxLength as f64, (*this).zone),
                );
                Self::CheckTypeIs(this, node, Type::OtherInternal());
            }
            IrOpcode::kNewArgumentsElements => {
                Self::CheckValueInputIs(
                    this,
                    node,
                    0,
                    Type::Range_f64(0.0, FixedArray::kMaxLength as f64, (*this).zone),
                );
                Self::CheckTypeIs(this, node, Type::OtherInternal());
            }
            IrOpcode::kNewConsString => {
                Self::CheckValueInputIs(this, node, 0, (*TypeCache::Get()).kStringLengthType);
                Self::CheckValueInputIs(this, node, 1, Type::String_());
                Self::CheckValueInputIs(this, node, 2, Type::String_());
                Self::CheckTypeIs(this, node, Type::String_());
            }
            IrOpcode::kAllocate => {
                Self::CheckValueInputIs(this, node, 0, Type::PlainNumber());
            }
            IrOpcode::kAllocateRaw => {
                // CheckValueInputIs(node, 0, Type::PlainNumber());
            }
            IrOpcode::kEnsureWritableFastElements => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::Internal());
                Self::CheckTypeIs(this, node, Type::Internal());
            }
            IrOpcode::kMaybeGrowFastElements => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::Internal());
                Self::CheckValueInputIs(this, node, 2, Type::Unsigned31());
                Self::CheckValueInputIs(this, node, 3, Type::Unsigned31());
                Self::CheckTypeIs(this, node, Type::Internal());
            }
            IrOpcode::kTransitionElementsKind => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kTransitionElementsKindOrCheckMap => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kChangeTaggedSignedToInt32 => {
                // Signed32 /\ Tagged -> Signed32 /\ UntaggedInt32
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from = Type::Intersect(Type::Signed32(), Type::Tagged());
                // Type to = Type::Intersect(Type::Signed32(), Type::UntaggedInt32());
                // CheckValueInputIs(node, 0, from));
                // CheckTypeIs(node, to));
            }
            IrOpcode::kChangeTaggedSignedToInt64 => {}
            IrOpcode::kChangeTaggedToInt32 => {
                // Signed32 /\ Tagged -> Signed32 /\ UntaggedInt32
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from = Type::Intersect(Type::Signed32(), Type::Tagged());
                // Type to = Type::Intersect(Type::Signed32(), Type::UntaggedInt32());
                // CheckValueInputIs(node, 0, from));
                // CheckTypeIs(node, to));
            }
            IrOpcode::kChangeTaggedToInt64 => {}
            IrOpcode::kChangeTaggedToUint32 => {
                // Unsigned32 /\ Tagged -> Unsigned32 /\ UntaggedInt32
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from = Type::Intersect(Type::Unsigned32(), Type::Tagged());
                // Type to =Type::Intersect(Type::Unsigned32(), Type::UntaggedInt32());
                // CheckValueInputIs(node, 0, from));
                // CheckTypeIs(node, to));
            }
            IrOpcode::kChangeTaggedToFloat64 => {
                // NumberOrUndefined /\ Tagged -> Number /\ UntaggedFloat64
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from = Type::Intersect(Type::Number(), Type::Tagged());
                // Type to = Type::Intersect(Type::Number(), Type::UntaggedFloat64());
                // CheckValueInputIs(node, 0, from));
                // CheckTypeIs(node, to));
            }
            IrOpcode::kChangeSmiOrHoleToFloat64 | IrOpcode::kChangeNumberOrHoleToFloat64 => {
                // NumberOrHole /\ Tagged -> Number /\ UntaggedFloat64
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from = Type::Intersect(Type::NumberOrHole(), Type::Tagged());
                // Type to = Type::Intersect(Type::Number(), Type::UntaggedFloat64());
                // CheckValueInputIs(node, 0, from));
                // CheckTypeIs(node, to));
            }
            IrOpcode::kChangeTaggedToTaggedSigned | IrOpcode::kChangeTaggedToTaggedPointer => {}
            IrOpcode::kTruncateTaggedToFloat64PreserveUndefined | IrOpcode::kTruncateTaggedToFloat64 => {
                // NumberOrUndefined /\ Tagged -> Number /\ UntaggedFloat64
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from = Type::Intersect(Type::NumberOrUndefined(),
                // Type::Tagged());
                // Type to = Type::Intersect(Type::Number(), Type::UntaggedFloat64());
                // CheckValueInputIs(node, 0, from));
                // CheckTypeIs(node, to));
            }
            IrOpcode::kChangeInt31ToTaggedSigned => {
                // Signed31 /\ UntaggedInt32 -> Signed31 /\ Tagged
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from =Type::Intersect(Type::Signed31(), Type::UntaggedInt32());
                // Type to = Type::Intersect(Type::Signed31(), Type::Tagged());
                // CheckValueInputIs(node, 0, from));
                // CheckTypeIs(node, to));
            }
            IrOpcode::kChangeInt32ToTagged => {
                // Signed32 /\ UntaggedInt32 -> Signed32 /\ Tagged
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from =Type::Intersect(Type::Signed32(), Type::UntaggedInt32());
                // Type to = Type::Intersect(Type::Signed32(), Type::Tagged());
                // CheckValueInputIs(node, 0, from));
                // CheckTypeIs(node, to));
            }
            IrOpcode::kChangeInt64ToTagged => {}
            IrOpcode::kChangeUint32ToTagged => {
                // Unsigned32 /\ UntaggedInt32 -> Unsigned32 /\ Tagged
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from=Type::Intersect(Type::Unsigned32(),Type::UntaggedInt32());
                // Type to = Type::Intersect(Type::Unsigned32(), Type::Tagged());
                // CheckValueInputIs(node, 0, from));
                // CheckTypeIs(node, to));
            }
            IrOpcode::kChangeUint64ToTagged => {}
            IrOpcode::kChangeFloat64ToTagged => {
                // Number /\ UntaggedFloat64 -> Number /\ Tagged
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from =Type::Intersect(Type::Number(), Type::UntaggedFloat64());
                // Type to = Type::Intersect(Type::Number(), Type::Tagged());
                // CheckValueInputIs(node, 0, from));
                // CheckTypeIs(node, to));
            }
            IrOpcode::kChangeFloat64ToTaggedPointer => {}
            IrOpcode::kChangeFloat64OrUndefinedToTagged => {}
            IrOpcode::kChangeTaggedToBit => {
                // Boolean /\ TaggedPtr -> Boolean /\ UntaggedInt1
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from = Type::Intersect(Type::Boolean(), Type::TaggedPtr());
                // Type to = Type::Intersect(Type::Boolean(), Type::UntaggedInt1());
                // CheckValueInputIs(node, 0, from));
                // CheckTypeIs(node, to));
            }
            IrOpcode::kChangeBitToTagged => {
                // Boolean /\ UntaggedInt1 -> Boolean /\ TaggedPtr
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from = Type::Intersect(Type::Boolean(), Type::UntaggedInt1());
                // Type to = Type::Intersect(Type::Boolean(), Type::TaggedPtr());
                // CheckValueInputIs(node, 0, from));
                // CheckTypeIs(node, to));
            }
            IrOpcode::kTruncateNumberOrOddballToWord32 => {
                // Number /\ Tagged -> Signed32 /\ UntaggedInt32
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from = Type::Intersect(Type::Number(), Type::Tagged());
                // Type to = Type::Intersect(Type::Number(), Type::UntaggedInt32());
                // CheckValueInputIs(node, 0, from));
                // CheckTypeIs(node, to));
            }
            IrOpcode::kTruncateSmiOrHoleToWord32 | IrOpcode::kTruncateNumberOrOddballOrHoleToWord32 => {
                // Number /\ Tagged -> Signed32 /\ UntaggedInt32
                // TODO(neis): Activate once ChangeRepresentation works in typer.
                // Type from = Type::Intersect(Type::Number(), Type::Tagged());
                // Type to = Type::Intersect(Type::Number(), Type::UntaggedInt32());
                // CheckValueInputIs(node, 0, from));
                // CheckTypeIs(node, to));
            }
            IrOpcode::kTruncateBigIntToWord64 => {
                Self::CheckValueInputIs(this, node, 0, Type::BigInt());
                Self::CheckTypeIs(this, node, Type::BigInt());
            }
            IrOpcode::kChangeInt64ToBigInt => {
                Self::CheckValueInputIs(this, node, 0, Type::SignedBigInt64());
                Self::CheckTypeIs(this, node, Type::SignedBigInt64());
            }
            IrOpcode::kChangeUint64ToBigInt => {
                Self::CheckValueInputIs(this, node, 0, Type::UnsignedBigInt64());
                Self::CheckTypeIs(this, node, Type::UnsignedBigInt64());
            }
            IrOpcode::kTruncateTaggedToBit | IrOpcode::kTruncateTaggedPointerToBit => {}
            IrOpcode::kCheckBounds => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, (*TypeCache::Get()).kPositiveSafeInteger);
                Self::CheckTypeIs(this, node, (*TypeCache::Get()).kPositiveSafeInteger);
            }
            IrOpcode::kCheckClosure => {
                // Any -> Function
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::Function());
            }
            IrOpcode::kCheckHeapObject => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
            }
            IrOpcode::kCheckIf => {
                Self::CheckValueInputIs(this, node, 0, Type::Boolean());
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kCheckInternalizedString => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::InternalizedString());
            }
            IrOpcode::kCheckMaps => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kCheckHomomorphic => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kCompareMaps => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::Boolean());
            }
            IrOpcode::kCheckNumber => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::Number());
            }
            IrOpcode::kCheckNumberOrUndefined => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::NumberOrUndefined());
            }
            IrOpcode::kCheckNumberFitsInt32 => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::Signed32());
            }
            IrOpcode::kCheckReceiver => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::Receiver());
            }
            IrOpcode::kCheckReceiverOrNullOrUndefined => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::ReceiverOrNullOrUndefined());
            }
            IrOpcode::kCheckSmi => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
            }
            IrOpcode::kCheckString => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::String_());
            }
            IrOpcode::kCheckStringOrStringWrapper => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::StringOrStringWrapper());
            }
            IrOpcode::kCheckStringOrOddball => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::StringOrOddball());
            }
            IrOpcode::kCheckSymbol => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::Symbol());
            }
            IrOpcode::kConvertReceiver => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::Any());
                Self::CheckValueInputIs(this, node, 2, Type::Any());
                Self::CheckTypeIs(this, node, Type::Receiver());
            }
            IrOpcode::kCheckedInt32Add
            | IrOpcode::kCheckedInt32Sub
            | IrOpcode::kCheckedInt32Div
            | IrOpcode::kCheckedInt32Mod
            | IrOpcode::kCheckedUint32Div
            | IrOpcode::kCheckedUint32Mod
            | IrOpcode::kCheckedInt32Mul
            | IrOpcode::kCheckedInt32ToTaggedSigned
            | IrOpcode::kCheckedInt64ToInt32
            | IrOpcode::kCheckedInt64ToAdditiveSafeInteger
            | IrOpcode::kCheckedInt64ToTaggedSigned
            | IrOpcode::kCheckedUint32Bounds
            | IrOpcode::kCheckedUint32ToInt32
            | IrOpcode::kCheckedUint32ToTaggedSigned
            | IrOpcode::kCheckedUint64Bounds
            | IrOpcode::kCheckedUint64ToInt32
            | IrOpcode::kCheckedUint64ToInt64
            | IrOpcode::kCheckedUint64ToTaggedSigned
            | IrOpcode::kCheckedFloat64ToInt32
            | IrOpcode::kCheckedFloat64ToAdditiveSafeInteger
            | IrOpcode::kCheckedFloat64ToInt64
            | IrOpcode::kCheckedInt32ToUint64
            | IrOpcode::kCheckedInt64ToUint64
            | IrOpcode::kCheckedFloat64ToUint64
            | IrOpcode::kCheckedTaggedSignedToInt32
            | IrOpcode::kCheckedTaggedToInt32
            | IrOpcode::kCheckedTaggedToArrayIndex
            | IrOpcode::kCheckedTaggedToAdditiveSafeInteger
            | IrOpcode::kCheckedTaggedToInt64
            | IrOpcode::kCheckedTaggedToUint64
            | IrOpcode::kCheckedTaggedToFloat64
            | IrOpcode::kCheckedTaggedToTaggedSigned
            | IrOpcode::kCheckedTaggedToTaggedPointer
            | IrOpcode::kCheckedTruncateTaggedToWord32
            | IrOpcode::kCheckedAdditiveSafeIntegerAdd
            | IrOpcode::kCheckedAdditiveSafeIntegerSub
            | IrOpcode::kCheckedInt64Add
            | IrOpcode::kCheckedInt64Sub
            | IrOpcode::kCheckedInt64Mul
            | IrOpcode::kCheckedInt64Div
            | IrOpcode::kCheckedInt64Mod
            | IrOpcode::kAssertType
            | IrOpcode::kVerifyType
            | IrOpcode::kCheckTurboshaftTypeOf => {}
            IrOpcode::kDoubleArrayMin | IrOpcode::kDoubleArrayMax => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::Number());
            }
            IrOpcode::kCheckFloat64Hole => {
                Self::CheckValueInputIs(this, node, 0, Type::NumberOrUndefinedOrHole());
                Self::CheckTypeIs(this, node, Type::NumberOrUndefined());
            }
            IrOpcode::kChangeFloat64HoleToTagged => {
                Self::CheckValueInputIs(this, node, 0, Type::NumberOrHole());
                Self::CheckTypeIs(this, node, Type::NumberOrUndefined());
            }
            IrOpcode::kChangeFloat64OrUndefinedOrHoleToTagged => {
                Self::CheckValueInputIs(this, node, 0, Type::NumberOrUndefinedOrHole());
                Self::CheckTypeIs(this, node, Type::NumberOrUndefinedOrHole());
            }
            IrOpcode::kCheckNotTaggedHole => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::NonInternal());
            }
            IrOpcode::kConvertTaggedHoleToUndefined => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::NonInternal());
            }
            IrOpcode::kCheckEqualsInternalizedString => {
                Self::CheckValueInputIs(this, node, 0, Type::InternalizedString());
                Self::CheckValueInputIs(this, node, 1, Type::Any());
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kCheckEqualsSymbol => {
                Self::CheckValueInputIs(this, node, 0, Type::Symbol());
                Self::CheckValueInputIs(this, node, 1, Type::Any());
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kLoadFieldByIndex => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::SignedSmall());
                Self::CheckTypeIs(this, node, Type::NonInternal());
            }
            IrOpcode::kLoadDictionaryField => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckValueInputIs(this, node, 1, Type::Any());
                Self::CheckValueInputIs(this, node, 2, Type::Any());
                Self::CheckValueInputIs(this, node, 3, Type::Any());
                Self::CheckTypeIs(this, node, Type::NonInternal());
            }
            IrOpcode::kLoadField | IrOpcode::kLoadMessage => {
                // Object -> fieldtype
                // TODO(rossberg): activate once machine ops are typed.
                // CheckValueInputIs(node, 0, Type::Object());
                // CheckTypeIs(node, FieldAccessOf(node->op()).type);
            }
            IrOpcode::kLoadElement | IrOpcode::kLoadStackArgument => {
                // Object -> elementtype
                // TODO(rossberg): activate once machine ops are typed.
                // CheckValueInputIs(node, 0, Type::Object());
                // CheckTypeIs(node, ElementAccessOf(node->op()).type));
            }
            IrOpcode::kLoadFromObject | IrOpcode::kLoadImmutableFromObject => {
                Self::CheckValueInputIs(this, node, 0, Type::Receiver());
            }
            IrOpcode::kLoadTypedElement => {}
            IrOpcode::kLoadDataViewElement => {}
            IrOpcode::kStoreField | IrOpcode::kStoreMessage => {
                // (Object, fieldtype) -> _|_
                // TODO(rossberg): activate once machine ops are typed.
                // CheckValueInputIs(node, 0, Type::Object());
                // CheckValueInputIs(node, 1, FieldAccessOf(node->op()).type));
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kStoreElement => {
                // (Object, elementtype) -> _|_
                // TODO(rossberg): activate once machine ops are typed.
                // CheckValueInputIs(node, 0, Type::Object());
                // CheckValueInputIs(node, 1, ElementAccessOf(node->op()).type));
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kStoreToObject | IrOpcode::kInitializeImmutableInObject => {
                // TODO(gsps): Can we check some types here?
            }
            IrOpcode::kTransitionAndStoreElement => {
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kTransitionAndStoreNumberElement => {
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kTransitionAndStoreNonNumberElement => {
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kStoreSignedSmallElement => {
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kStoreTypedElement => {
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kStoreDataViewElement => {
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kNumberSilenceNaN => {
                Self::CheckValueInputIs(this, node, 0, Type::NumberOrUndefined());
                Self::CheckTypeIs(this, node, Type::NumberOrUndefined());
            }
            IrOpcode::kMapGuard => {
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kTypeGuard => {
                Self::CheckTypeIs(this, node, TypeGuardTypeOf(Node::op(node)));
            }
            IrOpcode::kDateNow => {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(0, value_count);
                rt::check!(_cmp, V8_Fatal, c"0 == value_count");
                Self::CheckTypeIs(this, node, Type::Number());
            }
            IrOpcode::kCheckBigInt => {
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckTypeIs(this, node, Type::BigInt());
            }
            IrOpcode::kCheckedBigIntToBigInt64 => {
                Self::CheckValueInputIs(this, node, 0, Type::BigInt());
                Self::CheckTypeIs(this, node, Type::SignedBigInt64());
            }
            IrOpcode::kFastApiCall => {
                let _cmp = CmpGEImpl_i32_i32(value_count, 1);
                rt::check!(_cmp, V8_Fatal, c"value_count >= 1");
                Self::CheckValueInputIs(this, node, 0, Type::Any()); // receiver
            }
            IrOpcode::kGetContinuationPreservedEmbedderData => {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(value_count, 0);
                rt::check!(_cmp, V8_Fatal, c"value_count == 0");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(effect_count, 1);
                rt::check!(_cmp, V8_Fatal, c"effect_count == 1");
                Self::CheckTypeIs(this, node, Type::Any());
            }
            IrOpcode::kSetContinuationPreservedEmbedderData => {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(value_count, 1);
                rt::check!(_cmp, V8_Fatal, c"value_count == 1");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(effect_count, 1);
                rt::check!(_cmp, V8_Fatal, c"effect_count == 1");
                Self::CheckValueInputIs(this, node, 0, Type::Any());
                Self::CheckNotTyped(this, node);
            }
            IrOpcode::kSLVerifierHint => {
                // SLVerifierHint is internal to SimplifiedLowering and should never be
                // seen by the verifier.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            IrOpcode::kJSWasmCall => {
                let _cmp = CmpGEImpl_i32_i32(value_count, 3);
                rt::check!(_cmp, V8_Fatal, c"value_count >= 3");
                Self::CheckTypeIs(this, node, Type::Any());
                Self::CheckValueInputIs(this, node, 0, Type::Any()); // callee
            }
            IrOpcode::kWasmTypeCheck
            | IrOpcode::kWasmTypeCheckAbstract
            | IrOpcode::kWasmTypeCast
            | IrOpcode::kWasmTypeCastAbstract
            | IrOpcode::kRttCanon
            | IrOpcode::kNull
            | IrOpcode::kIsNull
            | IrOpcode::kIsNotNull
            | IrOpcode::kAssertNotNull
            | IrOpcode::kWasmAnyConvertExtern
            | IrOpcode::kWasmExternConvertAny
            | IrOpcode::kWasmStructGet
            | IrOpcode::kWasmStructSet
            | IrOpcode::kWasmArrayGet
            | IrOpcode::kWasmArraySet
            | IrOpcode::kWasmArrayLength
            | IrOpcode::kWasmArrayInitializeLength
            | IrOpcode::kStringAsWtf16
            | IrOpcode::kStringPrepareForGetCodeunit
            | IrOpcode::kLoadStackPointer
            | IrOpcode::kSetStackPointer => {
                // TODO(7748): What are the constraints here?
            }
            // Machine operators
            // -----------------------
            IrOpcode::kLoad
            | IrOpcode::kLoadImmutable
            | IrOpcode::kTrappingLoad
            | IrOpcode::kTrappingStore
            | IrOpcode::kLoadTrapOnNull
            | IrOpcode::kStoreTrapOnNull
            | IrOpcode::kStore
            | IrOpcode::kStorePair
            | IrOpcode::kStoreTrustedPointer
            | IrOpcode::kStackSlot
            | IrOpcode::kWord32And
            | IrOpcode::kWord32Or
            | IrOpcode::kWord32Xor
            | IrOpcode::kWord32Shl
            | IrOpcode::kWord32Shr
            | IrOpcode::kWord32Sar
            | IrOpcode::kWord32Rol
            | IrOpcode::kWord32Ror
            | IrOpcode::kWord32Equal
            | IrOpcode::kWord32Clz
            | IrOpcode::kWord32Ctz
            | IrOpcode::kWord32ReverseBits
            | IrOpcode::kWord32ReverseBytes
            | IrOpcode::kInt32AbsWithOverflow
            | IrOpcode::kWord32Popcnt
            | IrOpcode::kWord64And
            | IrOpcode::kWord64Or
            | IrOpcode::kWord64Xor
            | IrOpcode::kWord64Shl
            | IrOpcode::kWord64Shr
            | IrOpcode::kWord64Sar
            | IrOpcode::kWord64Rol
            | IrOpcode::kWord64Ror
            | IrOpcode::kWord64Clz
            | IrOpcode::kWord64Ctz
            | IrOpcode::kWord64RolLowerable
            | IrOpcode::kWord64RorLowerable
            | IrOpcode::kWord64ClzLowerable
            | IrOpcode::kWord64CtzLowerable
            | IrOpcode::kWord64Popcnt
            | IrOpcode::kWord64ReverseBits
            | IrOpcode::kWord64ReverseBytes
            | IrOpcode::kSimd128ReverseBytes
            | IrOpcode::kInt64AbsWithOverflow
            | IrOpcode::kWord64Equal
            | IrOpcode::kInt32Add
            | IrOpcode::kInt32AddWithOverflow
            | IrOpcode::kInt32Sub
            | IrOpcode::kInt32SubWithOverflow
            | IrOpcode::kInt32Mul
            | IrOpcode::kInt32MulWithOverflow
            | IrOpcode::kInt32MulHigh
            | IrOpcode::kInt32Div
            | IrOpcode::kInt32Mod
            | IrOpcode::kInt32LessThan
            | IrOpcode::kInt32LessThanOrEqual
            | IrOpcode::kUint32Div
            | IrOpcode::kUint32Mod
            | IrOpcode::kUint32MulHigh
            | IrOpcode::kUint32LessThan
            | IrOpcode::kUint32LessThanOrEqual
            | IrOpcode::kInt64Add
            | IrOpcode::kInt64AddWithOverflow
            | IrOpcode::kInt64Sub
            | IrOpcode::kInt64SubWithOverflow
            | IrOpcode::kInt64Mul
            | IrOpcode::kInt64MulHigh
            | IrOpcode::kInt64MulWithOverflow
            | IrOpcode::kInt64Div
            | IrOpcode::kInt64Mod
            | IrOpcode::kInt64LessThan
            | IrOpcode::kInt64LessThanOrEqual
            | IrOpcode::kUint64Div
            | IrOpcode::kUint64Mod
            | IrOpcode::kUint64MulHigh
            | IrOpcode::kUint64LessThan
            | IrOpcode::kUint64LessThanOrEqual
            | IrOpcode::kFloat32Add
            | IrOpcode::kFloat32Sub
            | IrOpcode::kFloat32Neg
            | IrOpcode::kFloat32Mul
            | IrOpcode::kFloat32Div
            | IrOpcode::kFloat32Abs
            | IrOpcode::kFloat32Sqrt
            | IrOpcode::kFloat32Equal
            | IrOpcode::kFloat32LessThan
            | IrOpcode::kFloat32LessThanOrEqual
            | IrOpcode::kFloat32Max
            | IrOpcode::kFloat32Min
            | IrOpcode::kFloat64Add
            | IrOpcode::kFloat64Sub
            | IrOpcode::kFloat64Neg
            | IrOpcode::kFloat64Mul
            | IrOpcode::kFloat64Div
            | IrOpcode::kFloat64Mod
            | IrOpcode::kFloat64Max
            | IrOpcode::kFloat64Min
            | IrOpcode::kFloat64Abs
            | IrOpcode::kFloat64Acos
            | IrOpcode::kFloat64Acosh
            | IrOpcode::kFloat64Asin
            | IrOpcode::kFloat64Asinh
            | IrOpcode::kFloat64Atan
            | IrOpcode::kFloat64Atan2
            | IrOpcode::kFloat64Atanh
            | IrOpcode::kFloat64Cbrt
            | IrOpcode::kFloat64Cos
            | IrOpcode::kFloat64Cosh
            | IrOpcode::kFloat64Exp
            | IrOpcode::kFloat64Expm1
            | IrOpcode::kFloat64Log
            | IrOpcode::kFloat64Log1p
            | IrOpcode::kFloat64Log10
            | IrOpcode::kFloat64Log2
            | IrOpcode::kFloat64Pow
            | IrOpcode::kFloat64Sin
            | IrOpcode::kFloat64Sinh
            | IrOpcode::kFloat64Sqrt
            | IrOpcode::kFloat64Tan
            | IrOpcode::kFloat64Tanh
            | IrOpcode::kFloat32RoundDown
            | IrOpcode::kFloat64RoundDown
            | IrOpcode::kFloat32RoundUp
            | IrOpcode::kFloat64RoundUp
            | IrOpcode::kFloat32RoundTruncate
            | IrOpcode::kFloat64RoundTruncate
            | IrOpcode::kFloat64RoundTiesAway
            | IrOpcode::kFloat32RoundTiesEven
            | IrOpcode::kFloat64RoundTiesEven
            | IrOpcode::kFloat64Equal
            | IrOpcode::kFloat64LessThan
            | IrOpcode::kFloat64LessThanOrEqual
            | IrOpcode::kTruncateInt64ToInt32
            | IrOpcode::kRoundFloat64ToInt32
            | IrOpcode::kRoundInt32ToFloat32
            | IrOpcode::kRoundInt64ToFloat32
            | IrOpcode::kRoundInt64ToFloat64
            | IrOpcode::kRoundUint32ToFloat32
            | IrOpcode::kRoundUint64ToFloat64
            | IrOpcode::kRoundUint64ToFloat32
            | IrOpcode::kTruncateFloat64ToFloat32
            | IrOpcode::kChangeFloat16RawBitsToFloat64
            | IrOpcode::kTruncateFloat64ToFloat16RawBits
            | IrOpcode::kTruncateFloat64ToWord32
            | IrOpcode::kBitcastFloat32ToInt32
            | IrOpcode::kBitcastFloat64ToInt64
            | IrOpcode::kBitcastInt32ToFloat32
            | IrOpcode::kBitcastInt64ToFloat64
            | IrOpcode::kBitcastTaggedToWord
            | IrOpcode::kBitcastTaggedToWordForTagAndSmiBits
            | IrOpcode::kBitcastWordToTagged
            | IrOpcode::kBitcastWordToTaggedSigned
            | IrOpcode::kChangeInt32ToInt64
            | IrOpcode::kChangeUint32ToUint64
            | IrOpcode::kChangeInt32ToFloat64
            | IrOpcode::kChangeInt64ToFloat64
            | IrOpcode::kChangeUint32ToFloat64
            | IrOpcode::kChangeFloat32ToFloat64
            | IrOpcode::kChangeFloat64ToInt32
            | IrOpcode::kChangeFloat64ToInt64
            | IrOpcode::kChangeFloat64ToUint32
            | IrOpcode::kChangeFloat64ToUint64
            | IrOpcode::kFloat64SilenceNaN
            | IrOpcode::kTruncateFloat64ToInt64
            | IrOpcode::kTruncateFloat64ToUint32
            | IrOpcode::kTruncateFloat32ToInt32
            | IrOpcode::kTruncateFloat32ToUint32
            | IrOpcode::kTryTruncateFloat32ToInt64
            | IrOpcode::kTryTruncateFloat64ToInt64
            | IrOpcode::kTryTruncateFloat32ToUint64
            | IrOpcode::kTryTruncateFloat64ToUint64
            | IrOpcode::kTryTruncateFloat64ToInt32
            | IrOpcode::kTryTruncateFloat64ToUint32
            | IrOpcode::kFloat64ExtractLowWord32
            | IrOpcode::kFloat64ExtractHighWord32
            | IrOpcode::kFloat64InsertLowWord32
            | IrOpcode::kFloat64InsertHighWord32
            | IrOpcode::kWord32Select
            | IrOpcode::kWord64Select
            | IrOpcode::kFloat32Select
            | IrOpcode::kFloat64Select
            | IrOpcode::kInt32PairAdd
            | IrOpcode::kInt32PairSub
            | IrOpcode::kInt32PairMul
            | IrOpcode::kWord32PairShl
            | IrOpcode::kWord32PairShr
            | IrOpcode::kWord32PairSar
            | IrOpcode::kLoadStackCheckOffset
            | IrOpcode::kLoadFramePointer
            | IrOpcode::kLoadParentFramePointer
            | IrOpcode::kLoadRootRegister
            | IrOpcode::kUnalignedLoad
            | IrOpcode::kUnalignedStore
            | IrOpcode::kMemoryBarrier
            | IrOpcode::kWord32AtomicLoad
            | IrOpcode::kWord32AtomicStore
            | IrOpcode::kWord32AtomicExchange
            | IrOpcode::kWord32AtomicCompareExchange
            | IrOpcode::kWord32AtomicAdd
            | IrOpcode::kWord32AtomicSub
            | IrOpcode::kWord32AtomicAnd
            | IrOpcode::kWord32AtomicOr
            | IrOpcode::kWord32AtomicXor
            | IrOpcode::kWord64AtomicLoad
            | IrOpcode::kWord64AtomicStore
            | IrOpcode::kWord64AtomicAdd
            | IrOpcode::kWord64AtomicSub
            | IrOpcode::kWord64AtomicAnd
            | IrOpcode::kWord64AtomicOr
            | IrOpcode::kWord64AtomicXor
            | IrOpcode::kWord64AtomicExchange
            | IrOpcode::kWord64AtomicCompareExchange
            | IrOpcode::kWord32AtomicPairLoad
            | IrOpcode::kWord32AtomicPairStore
            | IrOpcode::kWord32AtomicPairAdd
            | IrOpcode::kWord32AtomicPairSub
            | IrOpcode::kWord32AtomicPairAnd
            | IrOpcode::kWord32AtomicPairOr
            | IrOpcode::kWord32AtomicPairXor
            | IrOpcode::kWord32AtomicPairExchange
            | IrOpcode::kWord32AtomicPairCompareExchange
            | IrOpcode::kSignExtendWord8ToInt32
            | IrOpcode::kSignExtendWord16ToInt32
            | IrOpcode::kSignExtendWord8ToInt64
            | IrOpcode::kSignExtendWord16ToInt64
            | IrOpcode::kSignExtendWord32ToInt64
            | IrOpcode::kMajorGCForCompilerTesting
            | IrOpcode::kStaticAssert
            | IrOpcode::kStackPointerGreaterThan
            | IrOpcode::kTraceInstruction
            | IrOpcode::kF64x2Splat
            | IrOpcode::kF64x2ExtractLane
            | IrOpcode::kF64x2ReplaceLane
            | IrOpcode::kF64x2MoveLane
            | IrOpcode::kF64x2Abs
            | IrOpcode::kF64x2Neg
            | IrOpcode::kF64x2Sqrt
            | IrOpcode::kF64x2Add
            | IrOpcode::kF64x2Sub
            | IrOpcode::kF64x2Mul
            | IrOpcode::kF64x2Div
            | IrOpcode::kF64x2Min
            | IrOpcode::kF64x2Max
            | IrOpcode::kF64x2Eq
            | IrOpcode::kF64x2Ne
            | IrOpcode::kF64x2Lt
            | IrOpcode::kF64x2Le
            | IrOpcode::kF64x2Qfma
            | IrOpcode::kF64x2Qfms
            | IrOpcode::kF64x2Pmin
            | IrOpcode::kF64x2Pmax
            | IrOpcode::kF64x2Ceil
            | IrOpcode::kF64x2Floor
            | IrOpcode::kF64x2Trunc
            | IrOpcode::kF64x2NearestInt
            | IrOpcode::kF64x2ConvertLowI32x4S
            | IrOpcode::kF64x2ConvertLowI32x4U
            | IrOpcode::kF64x2PromoteLowF32x4
            | IrOpcode::kF32x4Splat
            | IrOpcode::kF32x4ExtractLane
            | IrOpcode::kF32x4ReplaceLane
            | IrOpcode::kF32x4MoveLane
            | IrOpcode::kF32x4SConvertI32x4
            | IrOpcode::kF32x4UConvertI32x4
            | IrOpcode::kF32x4Abs
            | IrOpcode::kF32x4Neg
            | IrOpcode::kF32x4Sqrt
            | IrOpcode::kF32x4Add
            | IrOpcode::kF32x4Sub
            | IrOpcode::kF32x4Mul
            | IrOpcode::kF32x4Div
            | IrOpcode::kF32x4Min
            | IrOpcode::kF32x4Max
            | IrOpcode::kF32x4Eq
            | IrOpcode::kF32x4Ne
            | IrOpcode::kF32x4Lt
            | IrOpcode::kF32x4Le
            | IrOpcode::kF32x4Gt
            | IrOpcode::kF32x4Ge
            | IrOpcode::kF32x4Qfma
            | IrOpcode::kF32x4Qfms
            | IrOpcode::kF32x4Pmin
            | IrOpcode::kF32x4Pmax
            | IrOpcode::kF32x4Ceil
            | IrOpcode::kF32x4Floor
            | IrOpcode::kF32x4Trunc
            | IrOpcode::kF32x4NearestInt
            | IrOpcode::kF32x4DemoteF64x2Zero
            | IrOpcode::kF16x8Splat
            | IrOpcode::kF16x8ExtractLane
            | IrOpcode::kF16x8ReplaceLane
            | IrOpcode::kF16x8MoveLane
            | IrOpcode::kF16x8Abs
            | IrOpcode::kF16x8Neg
            | IrOpcode::kF16x8Sqrt
            | IrOpcode::kF16x8Ceil
            | IrOpcode::kF16x8Floor
            | IrOpcode::kF16x8Trunc
            | IrOpcode::kF16x8NearestInt
            | IrOpcode::kF16x8Add
            | IrOpcode::kF16x8Sub
            | IrOpcode::kF16x8Mul
            | IrOpcode::kF16x8Div
            | IrOpcode::kF16x8Min
            | IrOpcode::kF16x8Max
            | IrOpcode::kF16x8Pmin
            | IrOpcode::kF16x8Pmax
            | IrOpcode::kF16x8Eq
            | IrOpcode::kF16x8Ne
            | IrOpcode::kF16x8Lt
            | IrOpcode::kF16x8Le
            | IrOpcode::kF16x8Gt
            | IrOpcode::kF16x8Ge
            | IrOpcode::kI16x8SConvertF16x8
            | IrOpcode::kI16x8UConvertF16x8
            | IrOpcode::kF16x8SConvertI16x8
            | IrOpcode::kF16x8UConvertI16x8
            | IrOpcode::kF16x8DemoteF32x4Zero
            | IrOpcode::kF16x8DemoteF64x2Zero
            | IrOpcode::kF32x4PromoteLowF16x8
            | IrOpcode::kF16x8Qfma
            | IrOpcode::kF16x8Qfms
            | IrOpcode::kI64x2Splat
            | IrOpcode::kI64x2SplatI32Pair
            | IrOpcode::kI64x2ExtractLane
            | IrOpcode::kI64x2ReplaceLane
            | IrOpcode::kI64x2MoveLane
            | IrOpcode::kI64x2ReplaceLaneI32Pair
            | IrOpcode::kI64x2Abs
            | IrOpcode::kI64x2Neg
            | IrOpcode::kI64x2SConvertI32x4Low
            | IrOpcode::kI64x2SConvertI32x4High
            | IrOpcode::kI64x2UConvertI32x4Low
            | IrOpcode::kI64x2UConvertI32x4High
            | IrOpcode::kI64x2BitMask
            | IrOpcode::kI64x2Shl
            | IrOpcode::kI64x2ShrS
            | IrOpcode::kI64x2Add
            | IrOpcode::kI64x2Sub
            | IrOpcode::kI64x2Mul
            | IrOpcode::kI64x2Eq
            | IrOpcode::kI64x2Ne
            | IrOpcode::kI64x2GtS
            | IrOpcode::kI64x2GeS
            | IrOpcode::kI64x2ShrU
            | IrOpcode::kI64x2ExtMulLowI32x4S
            | IrOpcode::kI64x2ExtMulHighI32x4S
            | IrOpcode::kI64x2ExtMulLowI32x4U
            | IrOpcode::kI64x2ExtMulHighI32x4U
            | IrOpcode::kI32x4Splat
            | IrOpcode::kI32x4ExtractLane
            | IrOpcode::kI32x4ReplaceLane
            | IrOpcode::kI32x4MoveLane
            | IrOpcode::kI32x4SConvertF32x4
            | IrOpcode::kI32x4SConvertI16x8Low
            | IrOpcode::kI32x4SConvertI16x8High
            | IrOpcode::kI32x4Neg
            | IrOpcode::kI32x4Shl
            | IrOpcode::kI32x4ShrS
            | IrOpcode::kI32x4Add
            | IrOpcode::kI32x4Sub
            | IrOpcode::kI32x4Mul
            | IrOpcode::kI32x4MinS
            | IrOpcode::kI32x4MaxS
            | IrOpcode::kI32x4Eq
            | IrOpcode::kI32x4Ne
            | IrOpcode::kI32x4LtS
            | IrOpcode::kI32x4LeS
            | IrOpcode::kI32x4GtS
            | IrOpcode::kI32x4GeS
            | IrOpcode::kI32x4UConvertF32x4
            | IrOpcode::kI32x4UConvertI16x8Low
            | IrOpcode::kI32x4UConvertI16x8High
            | IrOpcode::kI32x4ShrU
            | IrOpcode::kI32x4MinU
            | IrOpcode::kI32x4MaxU
            | IrOpcode::kI32x4LtU
            | IrOpcode::kI32x4LeU
            | IrOpcode::kI32x4GtU
            | IrOpcode::kI32x4GeU
            | IrOpcode::kI32x4Abs
            | IrOpcode::kI32x4BitMask
            | IrOpcode::kI32x4DotI16x8S
            | IrOpcode::kI32x4DotI8x16S
            | IrOpcode::kI32x4AddPairwise
            | IrOpcode::kI32x4ExtMulLowI16x8S
            | IrOpcode::kI32x4ExtMulHighI16x8S
            | IrOpcode::kI32x4ExtMulLowI16x8U
            | IrOpcode::kI32x4ExtMulHighI16x8U
            | IrOpcode::kI32x4ExtAddPairwiseI16x8S
            | IrOpcode::kI32x4ExtAddPairwiseI16x8U
            | IrOpcode::kI32x4TruncSatF64x2SZero
            | IrOpcode::kI32x4TruncSatF64x2UZero
            | IrOpcode::kI16x8Splat
            | IrOpcode::kI16x8ExtractLaneU
            | IrOpcode::kI16x8ExtractLaneS
            | IrOpcode::kI16x8ReplaceLane
            | IrOpcode::kI16x8MoveLane
            | IrOpcode::kI16x8SConvertI8x16Low
            | IrOpcode::kI16x8SConvertI8x16High
            | IrOpcode::kI16x8Neg
            | IrOpcode::kI16x8Shl
            | IrOpcode::kI16x8ShrS
            | IrOpcode::kI16x8SConvertI32x4
            | IrOpcode::kI16x8Add
            | IrOpcode::kI16x8AddSatS
            | IrOpcode::kI16x8Sub
            | IrOpcode::kI16x8SubSatS
            | IrOpcode::kI16x8Mul
            | IrOpcode::kI16x8MinS
            | IrOpcode::kI16x8MaxS
            | IrOpcode::kI16x8Eq
            | IrOpcode::kI16x8Ne
            | IrOpcode::kI16x8LtS
            | IrOpcode::kI16x8LeS
            | IrOpcode::kI16x8GtS
            | IrOpcode::kI16x8GeS
            | IrOpcode::kI16x8UConvertI8x16Low
            | IrOpcode::kI16x8UConvertI8x16High
            | IrOpcode::kI16x8ShrU
            | IrOpcode::kI16x8UConvertI32x4
            | IrOpcode::kI16x8AddSatU
            | IrOpcode::kI16x8SubSatU
            | IrOpcode::kI16x8MinU
            | IrOpcode::kI16x8MaxU
            | IrOpcode::kI16x8LtU
            | IrOpcode::kI16x8LeU
            | IrOpcode::kI16x8GtU
            | IrOpcode::kI16x8GeU
            | IrOpcode::kI16x8RoundingAverageU
            | IrOpcode::kI16x8Q15MulRSatS
            | IrOpcode::kI16x8Abs
            | IrOpcode::kI16x8BitMask
            | IrOpcode::kI16x8ExtMulLowI8x16S
            | IrOpcode::kI16x8ExtMulHighI8x16S
            | IrOpcode::kI16x8ExtMulLowI8x16U
            | IrOpcode::kI16x8ExtMulHighI8x16U
            | IrOpcode::kI16x8ExtAddPairwiseI8x16S
            | IrOpcode::kI16x8ExtAddPairwiseI8x16U
            | IrOpcode::kI8x16Splat
            | IrOpcode::kI8x16ExtractLaneU
            | IrOpcode::kI8x16ExtractLaneS
            | IrOpcode::kI8x16ReplaceLane
            | IrOpcode::kI8x16MoveLane
            | IrOpcode::kI8x16SConvertI16x8
            | IrOpcode::kI8x16Neg
            | IrOpcode::kI8x16Shl
            | IrOpcode::kI8x16ShrS
            | IrOpcode::kI8x16Add
            | IrOpcode::kI8x16AddSatS
            | IrOpcode::kI8x16Sub
            | IrOpcode::kI8x16SubSatS
            | IrOpcode::kI8x16MinS
            | IrOpcode::kI8x16MaxS
            | IrOpcode::kI8x16Eq
            | IrOpcode::kI8x16Ne
            | IrOpcode::kI8x16LtS
            | IrOpcode::kI8x16LeS
            | IrOpcode::kI8x16GtS
            | IrOpcode::kI8x16GeS
            | IrOpcode::kI8x16UConvertI16x8
            | IrOpcode::kI8x16AddSatU
            | IrOpcode::kI8x16SubSatU
            | IrOpcode::kI8x16ShrU
            | IrOpcode::kI8x16MinU
            | IrOpcode::kI8x16MaxU
            | IrOpcode::kI8x16LtU
            | IrOpcode::kI8x16LeU
            | IrOpcode::kI8x16GtU
            | IrOpcode::kI8x16GeU
            | IrOpcode::kI8x16RoundingAverageU
            | IrOpcode::kI8x16Popcnt
            | IrOpcode::kI8x16Abs
            | IrOpcode::kI8x16BitMask
            | IrOpcode::kS128Zero
            | IrOpcode::kS128Const
            | IrOpcode::kS128Not
            | IrOpcode::kS128And
            | IrOpcode::kS128Or
            | IrOpcode::kS128Xor
            | IrOpcode::kS128Select
            | IrOpcode::kS128AndNot
            | IrOpcode::kI8x16Swizzle
            | IrOpcode::kI8x16RelaxedLaneSelect
            | IrOpcode::kI16x8RelaxedLaneSelect
            | IrOpcode::kI32x4RelaxedLaneSelect
            | IrOpcode::kI64x2RelaxedLaneSelect
            | IrOpcode::kF32x4RelaxedMin
            | IrOpcode::kF32x4RelaxedMax
            | IrOpcode::kF64x2RelaxedMin
            | IrOpcode::kF64x2RelaxedMax
            | IrOpcode::kI32x4RelaxedTruncF32x4S
            | IrOpcode::kI32x4RelaxedTruncF32x4U
            | IrOpcode::kI32x4RelaxedTruncF64x2SZero
            | IrOpcode::kI32x4RelaxedTruncF64x2UZero
            | IrOpcode::kI16x8RelaxedQ15MulRS
            | IrOpcode::kI16x8DotI8x16I7x16S
            | IrOpcode::kI32x4DotI8x16I7x16AddS
            | IrOpcode::kI8x16AddReduce
            | IrOpcode::kI16x8AddReduce
            | IrOpcode::kI32x4AddReduce
            | IrOpcode::kI64x2AddReduce
            | IrOpcode::kF32x4AddReduce
            | IrOpcode::kF64x2AddReduce
            | IrOpcode::kI8x16Shuffle
            | IrOpcode::kI8x8Shuffle
            | IrOpcode::kI8x4Shuffle
            | IrOpcode::kI8x2Shuffle
            | IrOpcode::kI8x1Shuffle
            | IrOpcode::kV128AnyTrue
            | IrOpcode::kI64x2AllTrue
            | IrOpcode::kI32x4AllTrue
            | IrOpcode::kI16x8AllTrue
            | IrOpcode::kI8x16AllTrue
            | IrOpcode::kLoadTransform
            | IrOpcode::kLoadLane
            | IrOpcode::kStoreLane => {
                // TODO(rossberg): Check.
            }
            _ => {}
        }
    }
}

impl Verifier {
    pub unsafe fn Run(
        graph: *mut TFGraph,
        typing: Verifier_Typing,
        check_inputs: Verifier_CheckInputs,
        code_type: Verifier_CodeType,
    ) {
        rt::check!(!TFGraph::start(graph).is_null(), V8_Fatal, c"(graph->start()) != nullptr");
        rt::check!(!TFGraph::end(graph).is_null(), V8_Fatal, c"(graph->end()) != nullptr");
        rt::local!(zone, Zone);
        Zone::ctor(zone, Zone::allocator(TFGraph::zone(graph)), c"Run".as_ptr());
        let _zone = rt::guard(zone);
        let mut visitor = Verifier_Visitor::new(zone, typing, check_inputs, code_type);
        rt::local!(all, AllNodes);
        AllNodes::ctor(all, zone, graph, true);
        for node in rt::values(
            ZoneVector::<*mut Node>::begin(&raw mut (*all).reachable),
            ZoneVector::<*mut Node>::end(&raw mut (*all).reachable),
        ) {
            Verifier_Visitor::Check(&raw mut visitor, node, all);
        }
        // Check the uniqueness of projections.
        for proj in rt::values(
            ZoneVector::<*mut Node>::begin(&raw mut (*all).reachable),
            ZoneVector::<*mut Node>::end(&raw mut (*all).reachable),
        ) {
            if Node::opcode(proj) != IrOpcode::kProjection {
                continue;
            }
            let node = Node::InputAt(proj, 0);
            let range_3 = Node::uses(node);
            let mut begin_3 = range_3.begin();
            let end_3 = range_3.end();
            while begin_3.op_ne(end_3) {
                let other = begin_3.op_deref();
                if AllNodes::IsLive(all, other)
                    && other != proj
                    && Node::opcode(other) == IrOpcode::kProjection
                    && Node::InputAt(other, 0) == node
                    && ProjectionIndexOf(Node::op(other)) == ProjectionIndexOf(Node::op(proj))
                {
                    V8_Fatal(
                        c"Node #%d:%s has duplicate projections #%d and #%d".as_ptr(),
                        rt::va!(Node::id(node), Operator::mnemonic(Node::op(node)), Node::id(proj), Node::id(other)),
                    );
                }
                Node_Uses_const_iterator::op_inc(&raw mut begin_3);
            }
        }
    }
}

// -----------------------------------------------------------------------------

pub unsafe fn HasDominatingDef(
    schedule: *mut Schedule,
    node: *mut Node,
    container: *mut BasicBlock,
    use_block: *mut BasicBlock,
    mut use_pos: i32,
) -> bool {
    let mut block = use_block;
    loop {
        while use_pos >= 0 {
            if BasicBlock::NodeAt(block, use_pos as usize) == node {
                return true;
            }
            use_pos -= 1;
        }
        block = BasicBlock::dominator(block);
        if block.is_null() {
            break;
        }
        use_pos = (BasicBlock::NodeCount(block) as i32).wrapping_sub(1);
        if node == BasicBlock::control_input(block) {
            return true;
        }
    }
    false
}

pub unsafe fn Dominates(schedule: *mut Schedule, dominator: *mut Node, dominatee: *mut Node) -> bool {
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

pub unsafe fn CheckInputsDominate(schedule: *mut Schedule, block: *mut BasicBlock, node: *mut Node, mut use_pos: i32) {
    let mut j = Operator::ValueInputCount(Node::op(node)).wrapping_sub(1);
    while j >= 0 {
        let mut use_block = block;
        if Node::opcode(node) == IrOpcode::kPhi {
            use_block = BasicBlock::PredecessorAt(use_block, j as usize);
            use_pos = (BasicBlock::NodeCount(use_block) as i32).wrapping_sub(1);
        }
        let input = Node::InputAt(node, j);
        if !HasDominatingDef(schedule, Node::InputAt(node, j), block, use_block, use_pos) {
            V8_Fatal(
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
    // kEnd is an exception, as unreachable blocks resulting from kMerge
    // are not in the RPO.
    if Operator::ControlInputCount(Node::op(node)) == 1 && Node::opcode(node) != IrOpcode::kEnd {
        let ctl = NodeProperties::GetControlInput(node, 0);
        if !Dominates(schedule, ctl, node) {
            V8_Fatal(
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
    pub unsafe fn Run(schedule: *mut Schedule) {
        let count = Schedule::BasicBlockCount(schedule);
        rt::local!(tmp_zone, Zone);
        Zone::ctor(tmp_zone, Zone::allocator(Schedule::zone(schedule)), c"Run".as_ptr());
        let _tmp_zone = rt::guard(tmp_zone);
        let zone = tmp_zone;
        let start = Schedule::start(schedule);
        let rpo_order = Schedule::rpo_order(schedule);
        // Verify the RPO order contains only blocks from this schedule.
        let _cmp = CmpGEImpl_usize_usize(count, ZoneVector::<*mut BasicBlock>::size(rpo_order));
        rt::check!(_cmp, V8_Fatal, c"count >= rpo_order->size()");
        let mut b = ZoneVector::<*mut BasicBlock>::begin(rpo_order);
        while b != ZoneVector::<*mut BasicBlock>::end(rpo_order) {
            let _cmp =
                base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(*b, Schedule::GetBlockById(schedule, BasicBlock::id(*b)));
            rt::check!(_cmp, V8_Fatal, c"(*b) == schedule->GetBlockById((*b)->id())");
            // All predecessors and successors should be in rpo and in this schedule.
            let range_1 = BasicBlock::predecessors(*b);
            for at_1 in
                rt::each(ZoneVector::<*mut BasicBlock>::begin(range_1), ZoneVector::<*mut BasicBlock>::end(range_1))
            {
                let predecessor = *at_1 as *const BasicBlock;
                let _cmp = CmpGEImpl_i32_i32(BasicBlock::rpo_number(predecessor), 0);
                rt::check!(_cmp, V8_Fatal, c"predecessor->rpo_number() >= 0");
                let _cmp = base_CmpEQImpl_T_T_424_904f3::<BasicBlock>(
                    predecessor,
                    Schedule::GetBlockById(schedule, BasicBlock::id(predecessor)),
                );
                rt::check!(_cmp, V8_Fatal, c"predecessor == schedule->GetBlockById(predecessor->id())");
            }
            let range_2 = BasicBlock::successors(*b);
            for at_2 in
                rt::each(ZoneVector::<*mut BasicBlock>::begin(range_2), ZoneVector::<*mut BasicBlock>::end(range_2))
            {
                let successor = *at_2 as *const BasicBlock;
                let _cmp = CmpGEImpl_i32_i32(BasicBlock::rpo_number(successor), 0);
                rt::check!(_cmp, V8_Fatal, c"successor->rpo_number() >= 0");
                let _cmp = base_CmpEQImpl_T_T_424_904f3::<BasicBlock>(
                    successor,
                    Schedule::GetBlockById(schedule, BasicBlock::id(successor)),
                );
                rt::check!(_cmp, V8_Fatal, c"successor == schedule->GetBlockById(successor->id())");
            }
            b = b.add(1);
        }
        // Verify RPO numbers of blocks.
        // Start should be first.
        let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(start, *ZoneVector::<*mut BasicBlock>::at(rpo_order, 0));
        rt::check!(_cmp, V8_Fatal, c"start == rpo_order->at(0)");
        for b in 0..ZoneVector::<*mut BasicBlock>::size(rpo_order) {
            let block = *ZoneVector::<*mut BasicBlock>::at(rpo_order, b);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(b as i32, BasicBlock::rpo_number(block));
            rt::check!(_cmp, V8_Fatal, c"static_cast<int>(b) == block->rpo_number()");
            let dom = BasicBlock::dominator(block);
            if b == 0 {
                // All blocks except start should have a dominator.
                rt::check!(dom.is_null(), V8_Fatal, c"(dom) == nullptr");
            } else {
                // Check that the immediate dominator appears somewhere before the block.
                rt::check!(!dom.is_null(), V8_Fatal, c"(dom) != nullptr");
                let _cmp = CmpLTImpl_i32_i32(BasicBlock::rpo_number(dom), BasicBlock::rpo_number(block));
                rt::check!(_cmp, V8_Fatal, c"dom->rpo_number() < block->rpo_number()");
            }
        }
        // Verify that all blocks reachable from start are in the RPO.
        rt::local!(marked, BitVector);
        BitVector::ctor_i32(marked, count as i32, zone);
        {
            let mut queue = ZoneQueue::<*mut BasicBlock>::new(zone);
            let _queue = rt::guard(&raw mut queue);
            queue_BasicBlock_ptr_69c1::__Cr_push_T_64019(&raw mut queue.base, &raw const start);
            BitVector::Add(marked, BasicBlock::id(start).ToInt());
            while !queue_BasicBlock_ptr_69c1::__Cr_empty_const_58325(&raw const queue.base) {
                let block = *queue_BasicBlock_ptr_69c1::__Cr_front_c336d::<64>(&raw mut queue.base);
                queue_BasicBlock_ptr_69c1::__Cr_pop_d05ad::<64>(&raw mut queue.base);
                let mut s: usize = 0;
                while s < BasicBlock::SuccessorCount(block) {
                    let succ = BasicBlock::SuccessorAt(block, s);
                    if !BitVector::Contains(marked, BasicBlock::id(succ).ToInt()) {
                        BitVector::Add(marked, BasicBlock::id(succ).ToInt());
                        queue_BasicBlock_ptr_69c1::__Cr_push_T_64019(&raw mut queue.base, &raw const succ);
                    }
                    s += 1;
                }
            }
        }
        // Verify marked blocks are in the RPO.
        for i in 0..count as i32 {
            let block = Schedule::GetBlockById(schedule, BasicBlock_Id::FromInt(i));
            if BitVector::Contains(marked, i) {
                let _cmp = CmpGEImpl_i32_i32(BasicBlock::rpo_number(block), 0);
                rt::check!(_cmp, V8_Fatal, c"block->rpo_number() >= 0");
                let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(
                    block,
                    *ZoneVector::<*mut BasicBlock>::at(rpo_order, BasicBlock::rpo_number(block) as usize),
                );
                rt::check!(_cmp, V8_Fatal, c"block == rpo_order->at(block->rpo_number())");
            }
        }
        // Verify RPO blocks are marked.
        for b in 0..ZoneVector::<*mut BasicBlock>::size(rpo_order) {
            rt::check!(
                BitVector::Contains(marked, BasicBlock::id(*ZoneVector::<*mut BasicBlock>::at(rpo_order, b)).ToInt()),
                V8_Fatal,
                c"marked.Contains(rpo_order->at(b)->id().ToInt())"
            );
        }
        {
            // Verify the dominance relation.
            let mut dominators = ZoneVector::<*mut BitVector>::new(zone);
            ZoneVector::<*mut BitVector>::internal_resize_usize_T_6a373(
                &raw mut dominators,
                count,
                &std::ptr::null_mut::<BitVector>(),
            );
            // Compute a set of all the nodes that dominate a given node by using
            // a forward fixpoint. O(n^2).
            let mut queue = ZoneQueue::<*mut BasicBlock>::new(zone);
            let _queue_2 = rt::guard(&raw mut queue);
            queue_BasicBlock_ptr_69c1::__Cr_push_T_64019(&raw mut queue.base, &raw const start);
            *ZoneVector::<*mut BitVector>::op_index(&raw mut dominators, BasicBlock::id(start).ToSize()) =
                Zone::New_BitVector(zone, count as i32, zone);
            while !queue_BasicBlock_ptr_69c1::__Cr_empty_const_58325(&raw const queue.base) {
                let block = *queue_BasicBlock_ptr_69c1::__Cr_front_c336d::<64>(&raw mut queue.base);
                queue_BasicBlock_ptr_69c1::__Cr_pop_d05ad::<64>(&raw mut queue.base);
                let block_doms =
                    *ZoneVector::<*mut BitVector>::op_index(&raw mut dominators, BasicBlock::id(block).ToSize());
                let idom = BasicBlock::dominator(block);
                if !idom.is_null() && !BitVector::Contains(block_doms, BasicBlock::id(idom).ToInt()) {
                    V8_Fatal(
                        c"Block B%d is not dominated by B%d".as_ptr(),
                        rt::va!(BasicBlock::rpo_number(block), BasicBlock::rpo_number(idom)),
                    );
                }
                let mut s: usize = 0;
                while s < BasicBlock::SuccessorCount(block) {
                    let succ = BasicBlock::SuccessorAt(block, s);
                    let mut succ_doms =
                        *ZoneVector::<*mut BitVector>::op_index(&raw mut dominators, BasicBlock::id(succ).ToSize());
                    if succ_doms.is_null() {
                        // First time visiting the node. S.doms = B U B.doms
                        succ_doms = Zone::New_BitVector(zone, count as i32, zone);
                        BitVector::CopyFrom(succ_doms, block_doms);
                        BitVector::Add(succ_doms, BasicBlock::id(block).ToInt());
                        *ZoneVector::<*mut BitVector>::op_index(&raw mut dominators, BasicBlock::id(succ).ToSize()) =
                            succ_doms;
                        queue_BasicBlock_ptr_69c1::__Cr_push_T_64019(&raw mut queue.base, &raw const succ);
                    } else {
                        // Nth time visiting the successor. S.doms = S.doms ^ (B U B.doms)
                        let had = BitVector::Contains(succ_doms, BasicBlock::id(block).ToInt());
                        if had {
                            BitVector::Remove(succ_doms, BasicBlock::id(block).ToInt());
                        }
                        if BitVector::IntersectIsChanged(succ_doms, block_doms) {
                            queue_BasicBlock_ptr_69c1::__Cr_push_T_64019(&raw mut queue.base, &raw const succ);
                        }
                        if had {
                            BitVector::Add(succ_doms, BasicBlock::id(block).ToInt());
                        }
                    }
                    s += 1;
                }
            }
            // Verify the immediateness of dominators.
            let mut b = ZoneVector::<*mut BasicBlock>::begin(rpo_order);
            while b != ZoneVector::<*mut BasicBlock>::end(rpo_order) {
                'next: {
                    let block = *b;
                    let idom = BasicBlock::dominator(block);
                    if idom.is_null() {
                        break 'next;
                    }
                    let block_doms =
                        *ZoneVector::<*mut BitVector>::op_index(&raw mut dominators, BasicBlock::id(block).ToSize());
                    let mut begin_3 = BitVector::begin(block_doms);
                    let end_3 = BitVector::end(block_doms);
                    while !BitVector_IteratorBase::op_eq(&raw const begin_3.base, &raw const end_3.base) {
                        let id = BitVector_IteratorBase::op_deref(&raw const begin_3.base);
                        let dom = Schedule::GetBlockById(schedule, BasicBlock_Id::FromInt(id));
                        if dom != idom
                            && !BitVector::Contains(
                                *ZoneVector::<*mut BitVector>::op_index(
                                    &raw mut dominators,
                                    BasicBlock::id(idom).ToSize(),
                                ),
                                BasicBlock::id(dom).ToInt(),
                            )
                        {
                            V8_Fatal(
                                c"Block B%d is not immediately dominated by B%d".as_ptr(),
                                rt::va!(BasicBlock::rpo_number(block), BasicBlock::rpo_number(idom)),
                            );
                        }
                        BitVector_Iterator_::op_inc(&raw mut begin_3);
                    }
                }
                b = b.add(1);
            }
        }
        // Verify phis are placed in the block of their control input.
        let mut b = ZoneVector::<*mut BasicBlock>::begin(rpo_order);
        while b != ZoneVector::<*mut BasicBlock>::end(rpo_order) {
            let mut i = BasicBlock::begin(*b) as *const *mut Node;
            while i != BasicBlock::end(*b) as *const *mut Node {
                'next: {
                    let phi = *i;
                    if Node::opcode(phi) != IrOpcode::kPhi {
                        break 'next;
                    }
                    // TODO(titzer): Nasty special case. Phis from RawMachineAssembler
                    // schedules don't have control inputs.
                    if Node::InputCount(phi) > Operator::ValueInputCount(Node::op(phi)) {
                        let control = NodeProperties::GetControlInput(phi, 0);
                        rt::check!(
                            Node::opcode(control) == IrOpcode::kMerge || Node::opcode(control) == IrOpcode::kLoop,
                            V8_Fatal,
                            c"control->opcode() == IrOpcode::kMerge || control->opcode() == IrOpcode::kLoop"
                        );
                        let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(*b, Schedule::block(schedule, control));
                        rt::check!(_cmp, V8_Fatal, c"(*b) == schedule->block(control)");
                    }
                }
                i = i.add(1);
            }
            b = b.add(1);
        }
        // Verify that all uses are dominated by their definitions.
        let mut b = ZoneVector::<*mut BasicBlock>::begin(rpo_order);
        while b != ZoneVector::<*mut BasicBlock>::end(rpo_order) {
            let block = *b;
            // Check inputs to control for this block.
            let control = BasicBlock::control_input(block);
            if !control.is_null() {
                let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(block, Schedule::block(schedule, control));
                rt::check!(_cmp, V8_Fatal, c"block == schedule->block(control)");
                CheckInputsDominate(schedule, block, control, (BasicBlock::NodeCount(block) as i32).wrapping_sub(1));
            }
            // Check inputs for all nodes in the block.
            let mut i: usize = 0;
            while i < BasicBlock::NodeCount(block) {
                let node = BasicBlock::NodeAt(block, i);
                CheckInputsDominate(schedule, block, node, (i as i32).wrapping_sub(1));
                i += 1;
            }
            b = b.add(1);
        }
    }
}

/// Verifies properties of a graph, such as the well-formedness of inputs to
/// each node, etc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Verifier {
    pub _empty: u8,
}

pub type Verifier_Typing = u32;
impl Verifier {
    pub const TYPED: Verifier_Typing = 0;
    pub const UNTYPED: Verifier_Typing = 1;
}

pub type Verifier_CheckInputs = u32;
impl Verifier {
    pub const kValuesOnly: Verifier_CheckInputs = 0;
    pub const kAll: Verifier_CheckInputs = 1;
}

pub type Verifier_CodeType = u32;
impl Verifier {
    pub const kDefault: Verifier_CodeType = 0;
    pub const kWasm: Verifier_CodeType = 1;
}

/// Verifies properties of a schedule, such as dominance, phi placement, etc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleVerifier {
    pub _empty: u8,
}
