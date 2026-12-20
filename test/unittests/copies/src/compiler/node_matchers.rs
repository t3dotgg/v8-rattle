// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-matchers.h

use crate::src::base::flags::{Flags, base_op_and_T_T_da37f};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{
    BaseWithIndexAndDisplacementMatcher, Int32AddMatcher, Int32BinopMatcher, Int64AddMatcher, Int64BinopMatcher,
    ValueMatcher, address_option, kNegativeDisplacement, kPositiveDisplacement, op_or,
};
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::{OpParameter, Operator, compiler_OpEqualTo_686cf, compiler_OpHash_b52b5};

impl Int32AddMatcher {
    #[inline]
    pub unsafe fn compiler_ctor_Node_ptr_bool_7bff9(this: *mut Self, node: *mut Node, allow_input_swap: bool) {
        Int32BinopMatcher::compiler_ctor_Node_ptr_bool_ef23e(this as *mut Int32BinopMatcher, node, allow_input_swap);
        (*this).scale_ = -1;
        (*this).power_of_two_plus_one_ = false;
        Self::compiler_Initialize_Node_ptr_bool_05314(this, node, allow_input_swap);
    }
}

impl Int64AddMatcher {
    #[inline]
    pub unsafe fn compiler_ctor_Node_ptr_bool_58978(this: *mut Self, node: *mut Node, allow_input_swap: bool) {
        Int64BinopMatcher::compiler_ctor_Node_ptr_bool_21689(this as *mut Int64BinopMatcher, node, allow_input_swap);
        (*this).scale_ = -1;
        (*this).power_of_two_plus_one_ = false;
        Self::compiler_Initialize_Node_ptr_bool_df973(this, node, allow_input_swap);
    }
}

impl BaseWithIndexAndDisplacementMatcher<Int32AddMatcher> {
    #[inline]
    pub unsafe fn compiler_new_Node_ptr_d5c67(node: *mut Node) -> Self {
        let mut this = Self {
            matches_: false,
            index_: std::ptr::null_mut::<Node>(),
            scale_: 0,
            base_: std::ptr::null_mut::<Node>(),
            displacement_: std::ptr::null_mut::<Node>(),
            displacement_mode_: kPositiveDisplacement,
            _of: std::marker::PhantomData,
        };
        Self::compiler_Initialize_Node_ptr_AddressOptions_5bd98(
            &raw mut this,
            node,
            op_or(
                address_option::kAllowScale,
                if Operator::HasProperty(Node::op(node), Operator::kCommutative) {
                    address_option::kAllowInputSwap
                } else {
                    address_option::kAllowNone
                },
            ),
        );
        this
    }

    #[inline]
    pub unsafe fn compiler_Initialize_Node_ptr_AddressOptions_5bd98(
        this: *mut Self,
        node: *mut Node,
        options: Flags<u8, u8>,
    ) {
        // The BaseWithIndexAndDisplacementMatcher canonicalizes the order of
        // displacements and scale factors that are used as inputs, so instead of
        // enumerating all possible patterns by brute force, checking for node
        // clusters using the following templates in the following order suffices to
        // find all of the interesting cases (S = index * scale, B = base input, D =
        // displacement input):
        // (S + (B + D))
        // (S + (B + B))
        // (S + D)
        // (S + B)
        // ((S + D) + B)
        // ((S + B) + D)
        // ((B + D) + B)
        // ((B + B) + D)
        // (B + D)
        // (B + B)
        if Node::InputCount(node) < 2 {
            return;
        }
        rt::local!(m, Int32AddMatcher);
        Int32AddMatcher::compiler_ctor_Node_ptr_bool_7bff9(
            m,
            node,
            base_op_and_T_T_da37f(options, address_option::kAllowInputSwap).base_to_u8_const_a53a3() != 0,
        );
        let left = (*Int32BinopMatcher::left(m as *const Int32BinopMatcher)).base.base.node();
        let right = (*Int32BinopMatcher::right(m as *const Int32BinopMatcher)).base.base.node();
        let mut displacement: *mut Node = std::ptr::null_mut::<Node>();
        let mut base: *mut Node = std::ptr::null_mut::<Node>();
        let mut index: *mut Node = std::ptr::null_mut::<Node>();
        let mut scale_expression: *mut Node = std::ptr::null_mut::<Node>();
        let mut power_of_two_plus_one = false;
        let mut displacement_mode = kPositiveDisplacement;
        let mut scale: i32 = 0;
        if Int32AddMatcher::HasIndexInput(m) && Self::OwnedByAddressingOperand(left) {
            index = Int32AddMatcher::IndexInput(m);
            scale = Int32AddMatcher::scale(m);
            scale_expression = left;
            power_of_two_plus_one = Int32AddMatcher::power_of_two_plus_one(m);
            let mut match_found = false;
            if Node::opcode(right) == Int32AddMatcher::compiler_kSubOpcode_6c937
                && Self::OwnedByAddressingOperand(right)
            {
                rt::local!(right_matcher, Int32AddMatcher);
                Int32AddMatcher::compiler_ctor_Node_ptr_0f267(right_matcher, right);
                if (*Int32BinopMatcher::right(right_matcher as *const Int32BinopMatcher))
                    .base
                    .compiler_HasResolvedValue_const_a8ed3()
                {
                    // (S + (B - D))
                    base = (*Int32BinopMatcher::left(right_matcher as *const Int32BinopMatcher)).base.base.node();
                    displacement =
                        (*Int32BinopMatcher::right(right_matcher as *const Int32BinopMatcher)).base.base.node();
                    displacement_mode = kNegativeDisplacement;
                    match_found = true;
                }
            }
            if !match_found {
                if Node::opcode(right) == Int32AddMatcher::compiler_kAddOpcode_ae579
                    && Self::OwnedByAddressingOperand(right)
                {
                    rt::local!(right_matcher, Int32AddMatcher);
                    Int32AddMatcher::compiler_ctor_Node_ptr_0f267(right_matcher, right);
                    if (*Int32BinopMatcher::right(right_matcher as *const Int32BinopMatcher))
                        .base
                        .compiler_HasResolvedValue_const_a8ed3()
                    {
                        // (S + (B + D))
                        base = (*Int32BinopMatcher::left(right_matcher as *const Int32BinopMatcher)).base.base.node();
                        displacement =
                            (*Int32BinopMatcher::right(right_matcher as *const Int32BinopMatcher)).base.base.node();
                    } else {
                        // (S + (B + B))
                        base = right;
                    }
                } else if (*Int32BinopMatcher::right(m as *const Int32BinopMatcher))
                    .base
                    .compiler_HasResolvedValue_const_a8ed3()
                {
                    // (S + D)
                    displacement = right;
                } else {
                    // (S + B)
                    base = right;
                }
            }
        } else {
            let mut match_found = false;
            if Node::opcode(left) == Int32AddMatcher::compiler_kSubOpcode_6c937 && Self::OwnedByAddressingOperand(left)
            {
                rt::local!(left_matcher, Int32AddMatcher);
                Int32AddMatcher::compiler_ctor_Node_ptr_0f267(left_matcher, left);
                let left_left = (*Int32BinopMatcher::left(left_matcher as *const Int32BinopMatcher)).base.base.node();
                let left_right = (*Int32BinopMatcher::right(left_matcher as *const Int32BinopMatcher)).base.base.node();
                if (*Int32BinopMatcher::right(left_matcher as *const Int32BinopMatcher))
                    .base
                    .compiler_HasResolvedValue_const_a8ed3()
                {
                    if Int32AddMatcher::HasIndexInput(left_matcher) && Self::OwnedByAddressingOperand(left_left) {
                        // ((S - D) + B)
                        index = Int32AddMatcher::IndexInput(left_matcher);
                        scale = Int32AddMatcher::scale(left_matcher);
                        scale_expression = left_left;
                        power_of_two_plus_one = Int32AddMatcher::power_of_two_plus_one(left_matcher);
                        displacement = left_right;
                        displacement_mode = kNegativeDisplacement;
                        base = right;
                    } else {
                        // ((B - D) + B)
                        index = left_left;
                        displacement = left_right;
                        displacement_mode = kNegativeDisplacement;
                        base = right;
                    }
                    match_found = true;
                }
            }
            if !match_found {
                if Node::opcode(left) == Int32AddMatcher::compiler_kAddOpcode_ae579
                    && Self::OwnedByAddressingOperand(left)
                {
                    rt::local!(left_matcher, Int32AddMatcher);
                    Int32AddMatcher::compiler_ctor_Node_ptr_0f267(left_matcher, left);
                    let left_left =
                        (*Int32BinopMatcher::left(left_matcher as *const Int32BinopMatcher)).base.base.node();
                    let left_right =
                        (*Int32BinopMatcher::right(left_matcher as *const Int32BinopMatcher)).base.base.node();
                    if Int32AddMatcher::HasIndexInput(left_matcher) && Self::OwnedByAddressingOperand(left_left) {
                        if (*Int32BinopMatcher::right(left_matcher as *const Int32BinopMatcher))
                            .base
                            .compiler_HasResolvedValue_const_a8ed3()
                        {
                            // ((S + D) + B)
                            index = Int32AddMatcher::IndexInput(left_matcher);
                            scale = Int32AddMatcher::scale(left_matcher);
                            scale_expression = left_left;
                            power_of_two_plus_one = Int32AddMatcher::power_of_two_plus_one(left_matcher);
                            displacement = left_right;
                            base = right;
                        } else if (*Int32BinopMatcher::right(m as *const Int32BinopMatcher))
                            .base
                            .compiler_HasResolvedValue_const_a8ed3()
                        {
                            if Node::OwnedBy(left, node) {
                                // ((S + B) + D)
                                index = Int32AddMatcher::IndexInput(left_matcher);
                                scale = Int32AddMatcher::scale(left_matcher);
                                scale_expression = left_left;
                                power_of_two_plus_one = Int32AddMatcher::power_of_two_plus_one(left_matcher);
                                base = left_right;
                                displacement = right;
                            } else {
                                // (B + D)
                                base = left;
                                displacement = right;
                            }
                        } else {
                            // (B + B)
                            index = left;
                            base = right;
                        }
                    } else if (*Int32BinopMatcher::right(left_matcher as *const Int32BinopMatcher))
                        .base
                        .compiler_HasResolvedValue_const_a8ed3()
                    {
                        // ((B + D) + B)
                        index = left_left;
                        displacement = left_right;
                        base = right;
                    } else if (*Int32BinopMatcher::right(m as *const Int32BinopMatcher))
                        .base
                        .compiler_HasResolvedValue_const_a8ed3()
                    {
                        if Node::OwnedBy(left, node) {
                            // ((B + B) + D)
                            index = left_left;
                            base = left_right;
                            displacement = right;
                        } else {
                            // (B + D)
                            base = left;
                            displacement = right;
                        }
                    } else {
                        // (B + B)
                        index = left;
                        base = right;
                    }
                } else if (*Int32BinopMatcher::right(m as *const Int32BinopMatcher))
                    .base
                    .compiler_HasResolvedValue_const_a8ed3()
                {
                    // (B + D)
                    base = left;
                    displacement = right;
                } else {
                    // (B + B)
                    base = left;
                    index = right;
                }
            }
        }
        if !displacement.is_null() {
            if Node::opcode(displacement) == IrOpcode::kInt32Constant {
                if *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(
                    displacement,
                )) == 0
                {
                    displacement = std::ptr::null_mut::<Node>();
                }
            } else if *OpParameter::<isize, compiler_OpEqualTo_686cf<isize>, compiler_OpHash_b52b5<isize>>(Node::op(
                displacement,
            )) == 0
            {
                displacement = std::ptr::null_mut::<Node>();
            }
        }
        if power_of_two_plus_one {
            if !base.is_null() {
                // If the scale requires explicitly using the index as the base, but a
                // base is already part of the match, then the (1 << N + 1) scale factor
                // can't be folded into the match and the entire index * scale
                // calculation must be computed separately.
                index = scale_expression;
                scale = 0;
            } else {
                base = index;
            }
        }
        if base_op_and_T_T_da37f(options, address_option::kAllowScale).base_op_lnot_const_f94f3() && scale != 0 {
            index = scale_expression;
            scale = 0;
        }
        (*this).base_ = base;
        (*this).displacement_ = displacement;
        (*this).displacement_mode_ = displacement_mode;
        (*this).index_ = index;
        (*this).scale_ = scale;
        (*this).matches_ = true;
    }
}

impl BaseWithIndexAndDisplacementMatcher<Int64AddMatcher> {
    #[inline]
    pub unsafe fn compiler_new_Node_ptr_ff843(node: *mut Node) -> Self {
        let mut this = Self {
            matches_: false,
            index_: std::ptr::null_mut::<Node>(),
            scale_: 0,
            base_: std::ptr::null_mut::<Node>(),
            displacement_: std::ptr::null_mut::<Node>(),
            displacement_mode_: kPositiveDisplacement,
            _of: std::marker::PhantomData,
        };
        Self::compiler_Initialize_Node_ptr_AddressOptions_56c5a(
            &raw mut this,
            node,
            op_or(
                address_option::kAllowScale,
                if Operator::HasProperty(Node::op(node), Operator::kCommutative) {
                    address_option::kAllowInputSwap
                } else {
                    address_option::kAllowNone
                },
            ),
        );
        this
    }

    #[inline]
    pub unsafe fn compiler_Initialize_Node_ptr_AddressOptions_56c5a(
        this: *mut Self,
        node: *mut Node,
        options: Flags<u8, u8>,
    ) {
        // The BaseWithIndexAndDisplacementMatcher canonicalizes the order of
        // displacements and scale factors that are used as inputs, so instead of
        // enumerating all possible patterns by brute force, checking for node
        // clusters using the following templates in the following order suffices to
        // find all of the interesting cases (S = index * scale, B = base input, D =
        // displacement input):
        // (S + (B + D))
        // (S + (B + B))
        // (S + D)
        // (S + B)
        // ((S + D) + B)
        // ((S + B) + D)
        // ((B + D) + B)
        // ((B + B) + D)
        // (B + D)
        // (B + B)
        if Node::InputCount(node) < 2 {
            return;
        }
        rt::local!(m, Int64AddMatcher);
        Int64AddMatcher::compiler_ctor_Node_ptr_bool_58978(
            m,
            node,
            base_op_and_T_T_da37f(options, address_option::kAllowInputSwap).base_to_u8_const_a53a3() != 0,
        );
        let left = (*Int64BinopMatcher::left(m as *const Int64BinopMatcher)).base.base.node();
        let right = (*Int64BinopMatcher::right(m as *const Int64BinopMatcher)).base.base.node();
        let mut displacement: *mut Node = std::ptr::null_mut::<Node>();
        let mut base: *mut Node = std::ptr::null_mut::<Node>();
        let mut index: *mut Node = std::ptr::null_mut::<Node>();
        let mut scale_expression: *mut Node = std::ptr::null_mut::<Node>();
        let mut power_of_two_plus_one = false;
        let mut displacement_mode = kPositiveDisplacement;
        let mut scale: i32 = 0;
        if Int64AddMatcher::HasIndexInput(m) && Self::OwnedByAddressingOperand(left) {
            index = Int64AddMatcher::IndexInput(m);
            scale = Int64AddMatcher::scale(m);
            scale_expression = left;
            power_of_two_plus_one = Int64AddMatcher::power_of_two_plus_one(m);
            let mut match_found = false;
            if Node::opcode(right) == Int64AddMatcher::compiler_kSubOpcode_c4a0a
                && Self::OwnedByAddressingOperand(right)
            {
                rt::local!(right_matcher, Int64AddMatcher);
                Int64AddMatcher::compiler_ctor_Node_ptr_095cf(right_matcher, right);
                if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(Int64BinopMatcher::right(
                    right_matcher as *const Int64BinopMatcher,
                )
                    as *const ValueMatcher<isize, 28>)
                {
                    // (S + (B - D))
                    base = (*Int64BinopMatcher::left(right_matcher as *const Int64BinopMatcher)).base.base.node();
                    displacement =
                        (*Int64BinopMatcher::right(right_matcher as *const Int64BinopMatcher)).base.base.node();
                    displacement_mode = kNegativeDisplacement;
                    match_found = true;
                }
            }
            if !match_found {
                if Node::opcode(right) == Int64AddMatcher::compiler_kAddOpcode_8405a
                    && Self::OwnedByAddressingOperand(right)
                {
                    rt::local!(right_matcher, Int64AddMatcher);
                    Int64AddMatcher::compiler_ctor_Node_ptr_095cf(right_matcher, right);
                    if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(Int64BinopMatcher::right(
                        right_matcher as *const Int64BinopMatcher,
                    )
                        as *const ValueMatcher<isize, 28>)
                    {
                        // (S + (B + D))
                        base = (*Int64BinopMatcher::left(right_matcher as *const Int64BinopMatcher)).base.base.node();
                        displacement =
                            (*Int64BinopMatcher::right(right_matcher as *const Int64BinopMatcher)).base.base.node();
                    } else {
                        // (S + (B + B))
                        base = right;
                    }
                } else if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(Int64BinopMatcher::right(
                    m as *const Int64BinopMatcher,
                )
                    as *const ValueMatcher<isize, 28>)
                {
                    // (S + D)
                    displacement = right;
                } else {
                    // (S + B)
                    base = right;
                }
            }
        } else {
            let mut match_found = false;
            if Node::opcode(left) == Int64AddMatcher::compiler_kSubOpcode_c4a0a && Self::OwnedByAddressingOperand(left)
            {
                rt::local!(left_matcher, Int64AddMatcher);
                Int64AddMatcher::compiler_ctor_Node_ptr_095cf(left_matcher, left);
                let left_left = (*Int64BinopMatcher::left(left_matcher as *const Int64BinopMatcher)).base.base.node();
                let left_right = (*Int64BinopMatcher::right(left_matcher as *const Int64BinopMatcher)).base.base.node();
                if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(Int64BinopMatcher::right(
                    left_matcher as *const Int64BinopMatcher,
                )
                    as *const ValueMatcher<isize, 28>)
                {
                    if Int64AddMatcher::HasIndexInput(left_matcher) && Self::OwnedByAddressingOperand(left_left) {
                        // ((S - D) + B)
                        index = Int64AddMatcher::IndexInput(left_matcher);
                        scale = Int64AddMatcher::scale(left_matcher);
                        scale_expression = left_left;
                        power_of_two_plus_one = Int64AddMatcher::power_of_two_plus_one(left_matcher);
                        displacement = left_right;
                        displacement_mode = kNegativeDisplacement;
                        base = right;
                    } else {
                        // ((B - D) + B)
                        index = left_left;
                        displacement = left_right;
                        displacement_mode = kNegativeDisplacement;
                        base = right;
                    }
                    match_found = true;
                }
            }
            if !match_found {
                if Node::opcode(left) == Int64AddMatcher::compiler_kAddOpcode_8405a
                    && Self::OwnedByAddressingOperand(left)
                {
                    rt::local!(left_matcher, Int64AddMatcher);
                    Int64AddMatcher::compiler_ctor_Node_ptr_095cf(left_matcher, left);
                    let left_left =
                        (*Int64BinopMatcher::left(left_matcher as *const Int64BinopMatcher)).base.base.node();
                    let left_right =
                        (*Int64BinopMatcher::right(left_matcher as *const Int64BinopMatcher)).base.base.node();
                    if Int64AddMatcher::HasIndexInput(left_matcher) && Self::OwnedByAddressingOperand(left_left) {
                        if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(Int64BinopMatcher::right(
                            left_matcher as *const Int64BinopMatcher,
                        )
                            as *const ValueMatcher<isize, 28>)
                        {
                            // ((S + D) + B)
                            index = Int64AddMatcher::IndexInput(left_matcher);
                            scale = Int64AddMatcher::scale(left_matcher);
                            scale_expression = left_left;
                            power_of_two_plus_one = Int64AddMatcher::power_of_two_plus_one(left_matcher);
                            displacement = left_right;
                            base = right;
                        } else if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
                            Int64BinopMatcher::right(m as *const Int64BinopMatcher) as *const ValueMatcher<isize, 28>,
                        ) {
                            if Node::OwnedBy(left, node) {
                                // ((S + B) + D)
                                index = Int64AddMatcher::IndexInput(left_matcher);
                                scale = Int64AddMatcher::scale(left_matcher);
                                scale_expression = left_left;
                                power_of_two_plus_one = Int64AddMatcher::power_of_two_plus_one(left_matcher);
                                base = left_right;
                                displacement = right;
                            } else {
                                // (B + D)
                                base = left;
                                displacement = right;
                            }
                        } else {
                            // (B + B)
                            index = left;
                            base = right;
                        }
                    } else if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
                        Int64BinopMatcher::right(left_matcher as *const Int64BinopMatcher)
                            as *const ValueMatcher<isize, 28>,
                    ) {
                        // ((B + D) + B)
                        index = left_left;
                        displacement = left_right;
                        base = right;
                    } else if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
                        Int64BinopMatcher::right(m as *const Int64BinopMatcher) as *const ValueMatcher<isize, 28>,
                    ) {
                        if Node::OwnedBy(left, node) {
                            // ((B + B) + D)
                            index = left_left;
                            base = left_right;
                            displacement = right;
                        } else {
                            // (B + D)
                            base = left;
                            displacement = right;
                        }
                    } else {
                        // (B + B)
                        index = left;
                        base = right;
                    }
                } else if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(Int64BinopMatcher::right(
                    m as *const Int64BinopMatcher,
                )
                    as *const ValueMatcher<isize, 28>)
                {
                    // (B + D)
                    base = left;
                    displacement = right;
                } else {
                    // (B + B)
                    base = left;
                    index = right;
                }
            }
        }
        if !displacement.is_null() {
            if Node::opcode(displacement) == IrOpcode::kInt32Constant {
                if *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(
                    displacement,
                )) == 0
                {
                    displacement = std::ptr::null_mut::<Node>();
                }
            } else if *OpParameter::<isize, compiler_OpEqualTo_686cf<isize>, compiler_OpHash_b52b5<isize>>(Node::op(
                displacement,
            )) == 0
            {
                displacement = std::ptr::null_mut::<Node>();
            }
        }
        if power_of_two_plus_one {
            if !base.is_null() {
                // If the scale requires explicitly using the index as the base, but a
                // base is already part of the match, then the (1 << N + 1) scale factor
                // can't be folded into the match and the entire index * scale
                // calculation must be computed separately.
                index = scale_expression;
                scale = 0;
            } else {
                base = index;
            }
        }
        if base_op_and_T_T_da37f(options, address_option::kAllowScale).base_op_lnot_const_f94f3() && scale != 0 {
            index = scale_expression;
            scale = 0;
        }
        (*this).base_ = base;
        (*this).displacement_ = displacement;
        (*this).displacement_mode_ = displacement_mode;
        (*this).index_ = index;
        (*this).scale_ = scale;
        (*this).matches_ = true;
    }
}
