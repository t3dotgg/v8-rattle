// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-matchers.h

use crate::src::base::flags::{AddressOptions, bitand_4};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{
    AddressOption, BaseWithIndexAndDisplacement32Matcher, BaseWithIndexAndDisplacement64Matcher, DisplacementMode,
    Int32AddMatcher, Int32BinopMatcher, Int64AddMatcher, Int64BinopMatcher, ValueMatcher,
};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpHash, op_parameter};
use rt::{Place as _, Ptr, Text as _};

impl BaseWithIndexAndDisplacement32Matcher {
    #[inline]
    pub unsafe fn initialize(&self, node: Ptr<Node>, options: AddressOptions) {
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
        if node.input_count() < 2 {
            return;
        }
        rt::local!(
            Int32AddMatcher,
            m = Int32AddMatcher::construct_with_allow_input_swap::<
                { Int32AddMatcher::SUB_OPCODE as u32 },
                { Int32AddMatcher::ADD_OPCODE as u32 },
            >(node, bitand_4(options, AddressOption::AllowInputSwap).to_mask_type() != 0)
        );
        let left = Int32BinopMatcher::left(&*m).base.base.node();
        let right = Int32BinopMatcher::right(&*m).base.base.node();
        let mut displacement: Ptr<Node> = Ptr::null();
        let mut base: Ptr<Node> = Ptr::null();
        let mut index: Ptr<Node> = Ptr::null();
        let mut scale_expression: Ptr<Node> = Ptr::null();
        let mut power_of_two_plus_one = false;
        let mut displacement_mode = DisplacementMode::PositiveDisplacement;
        let mut scale: i32 = 0;
        if m.has_index_input() && Self::owned_by_addressing_operand(left) {
            index = m.index_input();
            scale = m.scale();
            scale_expression = left;
            power_of_two_plus_one = m.power_of_two_plus_one();
            let mut match_found = false;
            if right.opcode() == Int32AddMatcher::SUB_OPCODE && Self::owned_by_addressing_operand(right) {
                rt::local!(
                    Int32AddMatcher,
                    right_matcher = Int32AddMatcher::construct::<
                        { Int32AddMatcher::SUB_OPCODE as u32 },
                        { Int32AddMatcher::ADD_OPCODE as u32 },
                    >(right)
                );
                if Int32BinopMatcher::right(&*right_matcher).base.has_resolved_value_2() {
                    // (S + (B - D))
                    base = Int32BinopMatcher::left(&*right_matcher).base.base.node();
                    displacement = Int32BinopMatcher::right(&*right_matcher).base.base.node();
                    displacement_mode = DisplacementMode::NegativeDisplacement;
                    match_found = true;
                }
            }
            if !match_found {
                if right.opcode() == Int32AddMatcher::ADD_OPCODE && Self::owned_by_addressing_operand(right) {
                    rt::local!(
                        Int32AddMatcher,
                        right_matcher = Int32AddMatcher::construct::<
                            { Int32AddMatcher::SUB_OPCODE as u32 },
                            { Int32AddMatcher::ADD_OPCODE as u32 },
                        >(right)
                    );
                    if Int32BinopMatcher::right(&*right_matcher).base.has_resolved_value_2() {
                        // (S + (B + D))
                        base = Int32BinopMatcher::left(&*right_matcher).base.base.node();
                        displacement = Int32BinopMatcher::right(&*right_matcher).base.base.node();
                    } else {
                        // (S + (B + B))
                        base = right;
                    }
                } else if Int32BinopMatcher::right(&*m).base.has_resolved_value_2() {
                    // (S + D)
                    displacement = right;
                } else {
                    // (S + B)
                    base = right;
                }
            }
        } else {
            let mut match_found = false;
            if left.opcode() == Int32AddMatcher::SUB_OPCODE && Self::owned_by_addressing_operand(left) {
                rt::local!(
                    Int32AddMatcher,
                    left_matcher = Int32AddMatcher::construct::<
                        { Int32AddMatcher::SUB_OPCODE as u32 },
                        { Int32AddMatcher::ADD_OPCODE as u32 },
                    >(left)
                );
                let left_left = Int32BinopMatcher::left(&*left_matcher).base.base.node();
                let left_right = Int32BinopMatcher::right(&*left_matcher).base.base.node();
                if Int32BinopMatcher::right(&*left_matcher).base.has_resolved_value_2() {
                    if left_matcher.has_index_input() && Self::owned_by_addressing_operand(left_left) {
                        // ((S - D) + B)
                        index = left_matcher.index_input();
                        scale = left_matcher.scale();
                        scale_expression = left_left;
                        power_of_two_plus_one = left_matcher.power_of_two_plus_one();
                        displacement = left_right;
                        displacement_mode = DisplacementMode::NegativeDisplacement;
                        base = right;
                    } else {
                        // ((B - D) + B)
                        index = left_left;
                        displacement = left_right;
                        displacement_mode = DisplacementMode::NegativeDisplacement;
                        base = right;
                    }
                    match_found = true;
                }
            }
            if !match_found {
                if left.opcode() == Int32AddMatcher::ADD_OPCODE && Self::owned_by_addressing_operand(left) {
                    rt::local!(
                        Int32AddMatcher,
                        left_matcher = Int32AddMatcher::construct::<
                            { Int32AddMatcher::SUB_OPCODE as u32 },
                            { Int32AddMatcher::ADD_OPCODE as u32 },
                        >(left)
                    );
                    let left_left = Int32BinopMatcher::left(&*left_matcher).base.base.node();
                    let left_right = Int32BinopMatcher::right(&*left_matcher).base.base.node();
                    if left_matcher.has_index_input() && Self::owned_by_addressing_operand(left_left) {
                        if Int32BinopMatcher::right(&*left_matcher).base.has_resolved_value_2() {
                            // ((S + D) + B)
                            index = left_matcher.index_input();
                            scale = left_matcher.scale();
                            scale_expression = left_left;
                            power_of_two_plus_one = left_matcher.power_of_two_plus_one();
                            displacement = left_right;
                            base = right;
                        } else if Int32BinopMatcher::right(&*m).base.has_resolved_value_2() {
                            if left.owned_by(node) {
                                // ((S + B) + D)
                                index = left_matcher.index_input();
                                scale = left_matcher.scale();
                                scale_expression = left_left;
                                power_of_two_plus_one = left_matcher.power_of_two_plus_one();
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
                    } else if Int32BinopMatcher::right(&*left_matcher).base.has_resolved_value_2() {
                        // ((B + D) + B)
                        index = left_left;
                        displacement = left_right;
                        base = right;
                    } else if Int32BinopMatcher::right(&*m).base.has_resolved_value_2() {
                        if left.owned_by(node) {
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
                } else if Int32BinopMatcher::right(&*m).base.has_resolved_value_2() {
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
            if matches!(displacement.opcode(), IrOpcodeValue::Int32Constant) {
                if *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(displacement.op()) == 0 {
                    displacement = Ptr::null();
                }
            } else if *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(displacement.op()) == 0 {
                displacement = Ptr::null();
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
        if bitand_4(options, AddressOption::AllowScale).not() && scale != 0 {
            index = scale_expression;
            scale = 0;
        }
        self.m().base = base;
        self.m().displacement = displacement;
        self.m().displacement_mode = displacement_mode;
        self.m().index = index;
        self.m().scale = scale;
        self.m().matches = true;
    }
}

impl BaseWithIndexAndDisplacement64Matcher {
    #[inline]
    pub unsafe fn initialize(&self, node: Ptr<Node>, options: AddressOptions) {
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
        if node.input_count() < 2 {
            return;
        }
        rt::local!(
            Int64AddMatcher,
            m = Int64AddMatcher::construct_with_allow_input_swap::<
                { Int64AddMatcher::SUB_OPCODE as u32 },
                { Int64AddMatcher::ADD_OPCODE as u32 },
            >(node, bitand_4(options, AddressOption::AllowInputSwap).to_mask_type() != 0)
        );
        let left = Int64BinopMatcher::left(&*m).base.base.node();
        let right = Int64BinopMatcher::right(&*m).base.base.node();
        let mut displacement: Ptr<Node> = Ptr::null();
        let mut base: Ptr<Node> = Ptr::null();
        let mut index: Ptr<Node> = Ptr::null();
        let mut scale_expression: Ptr<Node> = Ptr::null();
        let mut power_of_two_plus_one = false;
        let mut displacement_mode = DisplacementMode::PositiveDisplacement;
        let mut scale: i32 = 0;
        if m.has_index_input() && Self::owned_by_addressing_operand(left) {
            index = m.index_input();
            scale = m.scale();
            scale_expression = left;
            power_of_two_plus_one = m.power_of_two_plus_one();
            let mut match_found = false;
            if right.opcode() == Int64AddMatcher::SUB_OPCODE && Self::owned_by_addressing_operand(right) {
                rt::local!(
                    Int64AddMatcher,
                    right_matcher = Int64AddMatcher::construct::<
                        { Int64AddMatcher::SUB_OPCODE as u32 },
                        { Int64AddMatcher::ADD_OPCODE as u32 },
                    >(right)
                );
                if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                    &*Int64BinopMatcher::right(&*right_matcher),
                ) {
                    // (S + (B - D))
                    base = Int64BinopMatcher::left(&*right_matcher).base.base.node();
                    displacement = Int64BinopMatcher::right(&*right_matcher).base.base.node();
                    displacement_mode = DisplacementMode::NegativeDisplacement;
                    match_found = true;
                }
            }
            if !match_found {
                if right.opcode() == Int64AddMatcher::ADD_OPCODE && Self::owned_by_addressing_operand(right) {
                    rt::local!(
                        Int64AddMatcher,
                        right_matcher = Int64AddMatcher::construct::<
                            { Int64AddMatcher::SUB_OPCODE as u32 },
                            { Int64AddMatcher::ADD_OPCODE as u32 },
                        >(right)
                    );
                    if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                        &*Int64BinopMatcher::right(&*right_matcher),
                    ) {
                        // (S + (B + D))
                        base = Int64BinopMatcher::left(&*right_matcher).base.base.node();
                        displacement = Int64BinopMatcher::right(&*right_matcher).base.base.node();
                    } else {
                        // (S + (B + B))
                        base = right;
                    }
                } else if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                    &*Int64BinopMatcher::right(&*m),
                ) {
                    // (S + D)
                    displacement = right;
                } else {
                    // (S + B)
                    base = right;
                }
            }
        } else {
            let mut match_found = false;
            if left.opcode() == Int64AddMatcher::SUB_OPCODE && Self::owned_by_addressing_operand(left) {
                rt::local!(
                    Int64AddMatcher,
                    left_matcher = Int64AddMatcher::construct::<
                        { Int64AddMatcher::SUB_OPCODE as u32 },
                        { Int64AddMatcher::ADD_OPCODE as u32 },
                    >(left)
                );
                let left_left = Int64BinopMatcher::left(&*left_matcher).base.base.node();
                let left_right = Int64BinopMatcher::right(&*left_matcher).base.base.node();
                if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                    &*Int64BinopMatcher::right(&*left_matcher),
                ) {
                    if left_matcher.has_index_input() && Self::owned_by_addressing_operand(left_left) {
                        // ((S - D) + B)
                        index = left_matcher.index_input();
                        scale = left_matcher.scale();
                        scale_expression = left_left;
                        power_of_two_plus_one = left_matcher.power_of_two_plus_one();
                        displacement = left_right;
                        displacement_mode = DisplacementMode::NegativeDisplacement;
                        base = right;
                    } else {
                        // ((B - D) + B)
                        index = left_left;
                        displacement = left_right;
                        displacement_mode = DisplacementMode::NegativeDisplacement;
                        base = right;
                    }
                    match_found = true;
                }
            }
            if !match_found {
                if left.opcode() == Int64AddMatcher::ADD_OPCODE && Self::owned_by_addressing_operand(left) {
                    rt::local!(
                        Int64AddMatcher,
                        left_matcher = Int64AddMatcher::construct::<
                            { Int64AddMatcher::SUB_OPCODE as u32 },
                            { Int64AddMatcher::ADD_OPCODE as u32 },
                        >(left)
                    );
                    let left_left = Int64BinopMatcher::left(&*left_matcher).base.base.node();
                    let left_right = Int64BinopMatcher::right(&*left_matcher).base.base.node();
                    if left_matcher.has_index_input() && Self::owned_by_addressing_operand(left_left) {
                        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                            &*Int64BinopMatcher::right(&*left_matcher),
                        ) {
                            // ((S + D) + B)
                            index = left_matcher.index_input();
                            scale = left_matcher.scale();
                            scale_expression = left_left;
                            power_of_two_plus_one = left_matcher.power_of_two_plus_one();
                            displacement = left_right;
                            base = right;
                        } else if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                            &*Int64BinopMatcher::right(&*m),
                        ) {
                            if left.owned_by(node) {
                                // ((S + B) + D)
                                index = left_matcher.index_input();
                                scale = left_matcher.scale();
                                scale_expression = left_left;
                                power_of_two_plus_one = left_matcher.power_of_two_plus_one();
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
                    } else if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                        &*Int64BinopMatcher::right(&*left_matcher),
                    ) {
                        // ((B + D) + B)
                        index = left_left;
                        displacement = left_right;
                        base = right;
                    } else if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                        &*Int64BinopMatcher::right(&*m),
                    ) {
                        if left.owned_by(node) {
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
                } else if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                    &*Int64BinopMatcher::right(&*m),
                ) {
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
            if matches!(displacement.opcode(), IrOpcodeValue::Int32Constant) {
                if *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(displacement.op()) == 0 {
                    displacement = Ptr::null();
                }
            } else if *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(displacement.op()) == 0 {
                displacement = Ptr::null();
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
        if bitand_4(options, AddressOption::AllowScale).not() && scale != 0 {
            index = scale_expression;
            scale = 0;
        }
        self.m().base = base;
        self.m().displacement = displacement;
        self.m().displacement_mode = displacement_mode;
        self.m().index = index;
        self.m().scale = scale;
        self.m().matches = true;
    }
}
