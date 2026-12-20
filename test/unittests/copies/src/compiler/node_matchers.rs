// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-matchers.h

use crate::src::base::flags::{Flags, bitand_4};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{
    AddMatcherInt32BinopMatcher, AddMatcherInt64BinopMatcher, AddressOption, BaseWithIndexAndDisplacementMatcher,
    BinopMatcherInt32Matcher, BinopMatcherInt64Matcher, DisplacementMode, ValueMatcher,
};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpHash, op_parameter};

impl BaseWithIndexAndDisplacementMatcher<AddMatcherInt32BinopMatcher> {
    #[inline]
    pub unsafe fn initialize(this: *mut Self, node: *mut Node, options: Flags<AddressOption, u8>) {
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
        if Node::input_count(node) < 2 {
            return;
        }
        rt::local!(
            AddMatcherInt32BinopMatcher,
            m = AddMatcherInt32BinopMatcher::construct_with_allow_input_swap::<
                { AddMatcherInt32BinopMatcher::SUB_OPCODE as u32 },
                { AddMatcherInt32BinopMatcher::ADD_OPCODE as u32 },
            >(node, bitand_4::<AddressOption, u8>(options, AddressOption::AllowInputSwap).to_u8() != 0)
        );
        let left = (*BinopMatcherInt32Matcher::left(m as *const BinopMatcherInt32Matcher)).base.base.node();
        let right = (*BinopMatcherInt32Matcher::right(m as *const BinopMatcherInt32Matcher)).base.base.node();
        let mut displacement: *mut Node = std::ptr::null_mut::<Node>();
        let mut base: *mut Node = std::ptr::null_mut::<Node>();
        let mut index: *mut Node = std::ptr::null_mut::<Node>();
        let mut scale_expression: *mut Node = std::ptr::null_mut::<Node>();
        let mut power_of_two_plus_one = false;
        let mut displacement_mode = DisplacementMode::PositiveDisplacement;
        let mut scale: i32 = 0;
        if AddMatcherInt32BinopMatcher::has_index_input(m) && Self::owned_by_addressing_operand(left) {
            index = AddMatcherInt32BinopMatcher::index_input(m);
            scale = AddMatcherInt32BinopMatcher::scale(m);
            scale_expression = left;
            power_of_two_plus_one = AddMatcherInt32BinopMatcher::power_of_two_plus_one(m);
            let mut match_found = false;
            if Node::opcode(right) == AddMatcherInt32BinopMatcher::SUB_OPCODE
                && Self::owned_by_addressing_operand(right)
            {
                rt::local!(
                    AddMatcherInt32BinopMatcher,
                    right_matcher = AddMatcherInt32BinopMatcher::construct::<
                        { AddMatcherInt32BinopMatcher::SUB_OPCODE as u32 },
                        { AddMatcherInt32BinopMatcher::ADD_OPCODE as u32 },
                    >(right)
                );
                if (*BinopMatcherInt32Matcher::right(right_matcher as *const BinopMatcherInt32Matcher))
                    .base
                    .has_resolved_value_2()
                {
                    // (S + (B - D))
                    base = (*BinopMatcherInt32Matcher::left(right_matcher as *const BinopMatcherInt32Matcher))
                        .base
                        .base
                        .node();
                    displacement = (*BinopMatcherInt32Matcher::right(right_matcher as *const BinopMatcherInt32Matcher))
                        .base
                        .base
                        .node();
                    displacement_mode = DisplacementMode::NegativeDisplacement;
                    match_found = true;
                }
            }
            if !match_found {
                if Node::opcode(right) == AddMatcherInt32BinopMatcher::ADD_OPCODE
                    && Self::owned_by_addressing_operand(right)
                {
                    rt::local!(
                        AddMatcherInt32BinopMatcher,
                        right_matcher = AddMatcherInt32BinopMatcher::construct::<
                            { AddMatcherInt32BinopMatcher::SUB_OPCODE as u32 },
                            { AddMatcherInt32BinopMatcher::ADD_OPCODE as u32 },
                        >(right)
                    );
                    if (*BinopMatcherInt32Matcher::right(right_matcher as *const BinopMatcherInt32Matcher))
                        .base
                        .has_resolved_value_2()
                    {
                        // (S + (B + D))
                        base = (*BinopMatcherInt32Matcher::left(right_matcher as *const BinopMatcherInt32Matcher))
                            .base
                            .base
                            .node();
                        displacement =
                            (*BinopMatcherInt32Matcher::right(right_matcher as *const BinopMatcherInt32Matcher))
                                .base
                                .base
                                .node();
                    } else {
                        // (S + (B + B))
                        base = right;
                    }
                } else if (*BinopMatcherInt32Matcher::right(m as *const BinopMatcherInt32Matcher))
                    .base
                    .has_resolved_value_2()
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
            if Node::opcode(left) == AddMatcherInt32BinopMatcher::SUB_OPCODE && Self::owned_by_addressing_operand(left)
            {
                rt::local!(
                    AddMatcherInt32BinopMatcher,
                    left_matcher = AddMatcherInt32BinopMatcher::construct::<
                        { AddMatcherInt32BinopMatcher::SUB_OPCODE as u32 },
                        { AddMatcherInt32BinopMatcher::ADD_OPCODE as u32 },
                    >(left)
                );
                let left_left =
                    (*BinopMatcherInt32Matcher::left(left_matcher as *const BinopMatcherInt32Matcher)).base.base.node();
                let left_right = (*BinopMatcherInt32Matcher::right(left_matcher as *const BinopMatcherInt32Matcher))
                    .base
                    .base
                    .node();
                if (*BinopMatcherInt32Matcher::right(left_matcher as *const BinopMatcherInt32Matcher))
                    .base
                    .has_resolved_value_2()
                {
                    if AddMatcherInt32BinopMatcher::has_index_input(left_matcher)
                        && Self::owned_by_addressing_operand(left_left)
                    {
                        // ((S - D) + B)
                        index = AddMatcherInt32BinopMatcher::index_input(left_matcher);
                        scale = AddMatcherInt32BinopMatcher::scale(left_matcher);
                        scale_expression = left_left;
                        power_of_two_plus_one = AddMatcherInt32BinopMatcher::power_of_two_plus_one(left_matcher);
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
                if Node::opcode(left) == AddMatcherInt32BinopMatcher::ADD_OPCODE
                    && Self::owned_by_addressing_operand(left)
                {
                    rt::local!(
                        AddMatcherInt32BinopMatcher,
                        left_matcher = AddMatcherInt32BinopMatcher::construct::<
                            { AddMatcherInt32BinopMatcher::SUB_OPCODE as u32 },
                            { AddMatcherInt32BinopMatcher::ADD_OPCODE as u32 },
                        >(left)
                    );
                    let left_left = (*BinopMatcherInt32Matcher::left(left_matcher as *const BinopMatcherInt32Matcher))
                        .base
                        .base
                        .node();
                    let left_right =
                        (*BinopMatcherInt32Matcher::right(left_matcher as *const BinopMatcherInt32Matcher))
                            .base
                            .base
                            .node();
                    if AddMatcherInt32BinopMatcher::has_index_input(left_matcher)
                        && Self::owned_by_addressing_operand(left_left)
                    {
                        if (*BinopMatcherInt32Matcher::right(left_matcher as *const BinopMatcherInt32Matcher))
                            .base
                            .has_resolved_value_2()
                        {
                            // ((S + D) + B)
                            index = AddMatcherInt32BinopMatcher::index_input(left_matcher);
                            scale = AddMatcherInt32BinopMatcher::scale(left_matcher);
                            scale_expression = left_left;
                            power_of_two_plus_one = AddMatcherInt32BinopMatcher::power_of_two_plus_one(left_matcher);
                            displacement = left_right;
                            base = right;
                        } else if (*BinopMatcherInt32Matcher::right(m as *const BinopMatcherInt32Matcher))
                            .base
                            .has_resolved_value_2()
                        {
                            if Node::owned_by(left, node) {
                                // ((S + B) + D)
                                index = AddMatcherInt32BinopMatcher::index_input(left_matcher);
                                scale = AddMatcherInt32BinopMatcher::scale(left_matcher);
                                scale_expression = left_left;
                                power_of_two_plus_one =
                                    AddMatcherInt32BinopMatcher::power_of_two_plus_one(left_matcher);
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
                    } else if (*BinopMatcherInt32Matcher::right(left_matcher as *const BinopMatcherInt32Matcher))
                        .base
                        .has_resolved_value_2()
                    {
                        // ((B + D) + B)
                        index = left_left;
                        displacement = left_right;
                        base = right;
                    } else if (*BinopMatcherInt32Matcher::right(m as *const BinopMatcherInt32Matcher))
                        .base
                        .has_resolved_value_2()
                    {
                        if Node::owned_by(left, node) {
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
                } else if (*BinopMatcherInt32Matcher::right(m as *const BinopMatcherInt32Matcher))
                    .base
                    .has_resolved_value_2()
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
            if matches!(Node::opcode(displacement), IrOpcodeValue::Int32Constant) {
                if *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(displacement)) == 0 {
                    displacement = std::ptr::null_mut::<Node>();
                }
            } else if *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(Node::op(displacement)) == 0 {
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
        if bitand_4::<AddressOption, u8>(options, AddressOption::AllowScale).not() && scale != 0 {
            index = scale_expression;
            scale = 0;
        }
        (*this).base = base;
        (*this).displacement = displacement;
        (*this).displacement_mode = displacement_mode;
        (*this).index = index;
        (*this).scale = scale;
        (*this).matches = true;
    }
}

impl BaseWithIndexAndDisplacementMatcher<AddMatcherInt64BinopMatcher> {
    #[inline]
    pub unsafe fn initialize(this: *mut Self, node: *mut Node, options: Flags<AddressOption, u8>) {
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
        if Node::input_count(node) < 2 {
            return;
        }
        rt::local!(
            AddMatcherInt64BinopMatcher,
            m = AddMatcherInt64BinopMatcher::construct_with_allow_input_swap::<
                { AddMatcherInt64BinopMatcher::SUB_OPCODE as u32 },
                { AddMatcherInt64BinopMatcher::ADD_OPCODE as u32 },
            >(node, bitand_4::<AddressOption, u8>(options, AddressOption::AllowInputSwap).to_u8() != 0)
        );
        let left = (*BinopMatcherInt64Matcher::left(m as *const BinopMatcherInt64Matcher)).base.base.node();
        let right = (*BinopMatcherInt64Matcher::right(m as *const BinopMatcherInt64Matcher)).base.base.node();
        let mut displacement: *mut Node = std::ptr::null_mut::<Node>();
        let mut base: *mut Node = std::ptr::null_mut::<Node>();
        let mut index: *mut Node = std::ptr::null_mut::<Node>();
        let mut scale_expression: *mut Node = std::ptr::null_mut::<Node>();
        let mut power_of_two_plus_one = false;
        let mut displacement_mode = DisplacementMode::PositiveDisplacement;
        let mut scale: i32 = 0;
        if AddMatcherInt64BinopMatcher::has_index_input(m) && Self::owned_by_addressing_operand(left) {
            index = AddMatcherInt64BinopMatcher::index_input(m);
            scale = AddMatcherInt64BinopMatcher::scale(m);
            scale_expression = left;
            power_of_two_plus_one = AddMatcherInt64BinopMatcher::power_of_two_plus_one(m);
            let mut match_found = false;
            if Node::opcode(right) == AddMatcherInt64BinopMatcher::SUB_OPCODE
                && Self::owned_by_addressing_operand(right)
            {
                rt::local!(
                    AddMatcherInt64BinopMatcher,
                    right_matcher = AddMatcherInt64BinopMatcher::construct::<
                        { AddMatcherInt64BinopMatcher::SUB_OPCODE as u32 },
                        { AddMatcherInt64BinopMatcher::ADD_OPCODE as u32 },
                    >(right)
                );
                if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                    BinopMatcherInt64Matcher::right(right_matcher as *const BinopMatcherInt64Matcher)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) {
                    // (S + (B - D))
                    base = (*BinopMatcherInt64Matcher::left(right_matcher as *const BinopMatcherInt64Matcher))
                        .base
                        .base
                        .node();
                    displacement = (*BinopMatcherInt64Matcher::right(right_matcher as *const BinopMatcherInt64Matcher))
                        .base
                        .base
                        .node();
                    displacement_mode = DisplacementMode::NegativeDisplacement;
                    match_found = true;
                }
            }
            if !match_found {
                if Node::opcode(right) == AddMatcherInt64BinopMatcher::ADD_OPCODE
                    && Self::owned_by_addressing_operand(right)
                {
                    rt::local!(
                        AddMatcherInt64BinopMatcher,
                        right_matcher = AddMatcherInt64BinopMatcher::construct::<
                            { AddMatcherInt64BinopMatcher::SUB_OPCODE as u32 },
                            { AddMatcherInt64BinopMatcher::ADD_OPCODE as u32 },
                        >(right)
                    );
                    if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                        BinopMatcherInt64Matcher::right(right_matcher as *const BinopMatcherInt64Matcher)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ) {
                        // (S + (B + D))
                        base = (*BinopMatcherInt64Matcher::left(right_matcher as *const BinopMatcherInt64Matcher))
                            .base
                            .base
                            .node();
                        displacement =
                            (*BinopMatcherInt64Matcher::right(right_matcher as *const BinopMatcherInt64Matcher))
                                .base
                                .base
                                .node();
                    } else {
                        // (S + (B + B))
                        base = right;
                    }
                } else if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                    BinopMatcherInt64Matcher::right(m as *const BinopMatcherInt64Matcher)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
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
            if Node::opcode(left) == AddMatcherInt64BinopMatcher::SUB_OPCODE && Self::owned_by_addressing_operand(left)
            {
                rt::local!(
                    AddMatcherInt64BinopMatcher,
                    left_matcher = AddMatcherInt64BinopMatcher::construct::<
                        { AddMatcherInt64BinopMatcher::SUB_OPCODE as u32 },
                        { AddMatcherInt64BinopMatcher::ADD_OPCODE as u32 },
                    >(left)
                );
                let left_left =
                    (*BinopMatcherInt64Matcher::left(left_matcher as *const BinopMatcherInt64Matcher)).base.base.node();
                let left_right = (*BinopMatcherInt64Matcher::right(left_matcher as *const BinopMatcherInt64Matcher))
                    .base
                    .base
                    .node();
                if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                    BinopMatcherInt64Matcher::right(left_matcher as *const BinopMatcherInt64Matcher)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) {
                    if AddMatcherInt64BinopMatcher::has_index_input(left_matcher)
                        && Self::owned_by_addressing_operand(left_left)
                    {
                        // ((S - D) + B)
                        index = AddMatcherInt64BinopMatcher::index_input(left_matcher);
                        scale = AddMatcherInt64BinopMatcher::scale(left_matcher);
                        scale_expression = left_left;
                        power_of_two_plus_one = AddMatcherInt64BinopMatcher::power_of_two_plus_one(left_matcher);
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
                if Node::opcode(left) == AddMatcherInt64BinopMatcher::ADD_OPCODE
                    && Self::owned_by_addressing_operand(left)
                {
                    rt::local!(
                        AddMatcherInt64BinopMatcher,
                        left_matcher = AddMatcherInt64BinopMatcher::construct::<
                            { AddMatcherInt64BinopMatcher::SUB_OPCODE as u32 },
                            { AddMatcherInt64BinopMatcher::ADD_OPCODE as u32 },
                        >(left)
                    );
                    let left_left = (*BinopMatcherInt64Matcher::left(left_matcher as *const BinopMatcherInt64Matcher))
                        .base
                        .base
                        .node();
                    let left_right =
                        (*BinopMatcherInt64Matcher::right(left_matcher as *const BinopMatcherInt64Matcher))
                            .base
                            .base
                            .node();
                    if AddMatcherInt64BinopMatcher::has_index_input(left_matcher)
                        && Self::owned_by_addressing_operand(left_left)
                    {
                        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                            BinopMatcherInt64Matcher::right(left_matcher as *const BinopMatcherInt64Matcher)
                                as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                        ) {
                            // ((S + D) + B)
                            index = AddMatcherInt64BinopMatcher::index_input(left_matcher);
                            scale = AddMatcherInt64BinopMatcher::scale(left_matcher);
                            scale_expression = left_left;
                            power_of_two_plus_one = AddMatcherInt64BinopMatcher::power_of_two_plus_one(left_matcher);
                            displacement = left_right;
                            base = right;
                        } else if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                            BinopMatcherInt64Matcher::right(m as *const BinopMatcherInt64Matcher)
                                as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                        ) {
                            if Node::owned_by(left, node) {
                                // ((S + B) + D)
                                index = AddMatcherInt64BinopMatcher::index_input(left_matcher);
                                scale = AddMatcherInt64BinopMatcher::scale(left_matcher);
                                scale_expression = left_left;
                                power_of_two_plus_one =
                                    AddMatcherInt64BinopMatcher::power_of_two_plus_one(left_matcher);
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
                        BinopMatcherInt64Matcher::right(left_matcher as *const BinopMatcherInt64Matcher)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ) {
                        // ((B + D) + B)
                        index = left_left;
                        displacement = left_right;
                        base = right;
                    } else if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                        BinopMatcherInt64Matcher::right(m as *const BinopMatcherInt64Matcher)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ) {
                        if Node::owned_by(left, node) {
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
                    BinopMatcherInt64Matcher::right(m as *const BinopMatcherInt64Matcher)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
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
            if matches!(Node::opcode(displacement), IrOpcodeValue::Int32Constant) {
                if *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(displacement)) == 0 {
                    displacement = std::ptr::null_mut::<Node>();
                }
            } else if *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(Node::op(displacement)) == 0 {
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
        if bitand_4::<AddressOption, u8>(options, AddressOption::AllowScale).not() && scale != 0 {
            index = scale_expression;
            scale = 0;
        }
        (*this).base = base;
        (*this).displacement = displacement;
        (*this).displacement_mode = displacement_mode;
        (*this).index = index;
        (*this).scale = scale;
        (*this).matches = true;
    }
}
