// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-matchers.h

use crate::src::compiler::node::{Edge, Node, Node_UseEdges_iterator};
use crate::src::compiler::node_matchers::{
    DisplacementMode, Int32AddMatcher, Int32BinopMatcher, Int64AddMatcher, Int64BinopMatcher, ValueMatcher_isize_28,
    address_option, kNegativeDisplacement, kPositiveDisplacement, op_or,
};
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::{OpParameter_i32, OpParameter_isize, Operator};
use crate::test_::unittests::copies::src::base::flags::{AddressOptions, op_and_AddressOptions_ref_AddressOption};

impl Int32AddMatcher {
    #[inline]
    pub unsafe fn ctor_bool(this: *mut Self, node: *mut Node, allow_input_swap: bool) {
        Int32BinopMatcher::ctor_bool(this as *mut Int32BinopMatcher, node, allow_input_swap);
        (*this).scale_ = -1;
        (*this).power_of_two_plus_one_ = false;
        Self::Initialize(this, node, allow_input_swap);
    }
}

impl Int64AddMatcher {
    #[inline]
    pub unsafe fn ctor_bool(this: *mut Self, node: *mut Node, allow_input_swap: bool) {
        Int64BinopMatcher::ctor_bool(this as *mut Int64BinopMatcher, node, allow_input_swap);
        (*this).scale_ = -1;
        (*this).power_of_two_plus_one_ = false;
        Self::Initialize(this, node, allow_input_swap);
    }
}

impl Int32AddMatcher {
    #[inline]
    pub unsafe fn HasIndexInput(this: *const Self) -> bool { (*this).scale_ != -1 }
}

impl Int64AddMatcher {
    #[inline]
    pub unsafe fn HasIndexInput(this: *const Self) -> bool { (*this).scale_ != -1 }
}

impl Int32AddMatcher {
    #[inline]
    pub unsafe fn IndexInput(this: *const Self) -> *mut Node {
        Node::InputAt((*Int32BinopMatcher::left(this as *const Int32BinopMatcher)).base.base.node(), 0)
    }
}

impl Int64AddMatcher {
    #[inline]
    pub unsafe fn IndexInput(this: *const Self) -> *mut Node {
        Node::InputAt((*Int64BinopMatcher::left(this as *const Int64BinopMatcher)).base.base.node(), 0)
    }
}

impl Int32AddMatcher {
    #[inline]
    pub unsafe fn scale(this: *const Self) -> i32 { (*this).scale_ }
}

impl Int64AddMatcher {
    #[inline]
    pub unsafe fn scale(this: *const Self) -> i32 { (*this).scale_ }
}

impl Int32AddMatcher {
    #[inline]
    pub unsafe fn power_of_two_plus_one(this: *const Self) -> bool { (*this).power_of_two_plus_one_ }
}

impl Int64AddMatcher {
    #[inline]
    pub unsafe fn power_of_two_plus_one(this: *const Self) -> bool { (*this).power_of_two_plus_one_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseWithIndexAndDisplacement32Matcher {
    pub matches_: bool,
    pub index_: *mut Node,
    pub scale_: i32,
    pub base_: *mut Node,
    pub displacement_: *mut Node,
    pub displacement_mode_: DisplacementMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseWithIndexAndDisplacement64Matcher {
    pub matches_: bool,
    pub index_: *mut Node,
    pub scale_: i32,
    pub base_: *mut Node,
    pub displacement_: *mut Node,
    pub displacement_mode_: DisplacementMode,
}

impl BaseWithIndexAndDisplacement32Matcher {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let mut this = Self {
            matches_: false,
            index_: std::ptr::null_mut::<Node>(),
            scale_: 0,
            base_: std::ptr::null_mut::<Node>(),
            displacement_: std::ptr::null_mut::<Node>(),
            displacement_mode_: kPositiveDisplacement,
        };
        Self::Initialize(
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
}

impl BaseWithIndexAndDisplacement64Matcher {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let mut this = Self {
            matches_: false,
            index_: std::ptr::null_mut::<Node>(),
            scale_: 0,
            base_: std::ptr::null_mut::<Node>(),
            displacement_: std::ptr::null_mut::<Node>(),
            displacement_mode_: kPositiveDisplacement,
        };
        Self::Initialize(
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
}

impl BaseWithIndexAndDisplacement32Matcher {
    #[inline]
    pub unsafe fn matches(this: *const Self) -> bool { (*this).matches_ }
}

impl BaseWithIndexAndDisplacement64Matcher {
    #[inline]
    pub unsafe fn matches(this: *const Self) -> bool { (*this).matches_ }
}

impl BaseWithIndexAndDisplacement32Matcher {
    #[inline]
    pub unsafe fn index(this: *const Self) -> *mut Node { (*this).index_ }
}

impl BaseWithIndexAndDisplacement64Matcher {
    #[inline]
    pub unsafe fn index(this: *const Self) -> *mut Node { (*this).index_ }
}

impl BaseWithIndexAndDisplacement32Matcher {
    #[inline]
    pub unsafe fn scale(this: *const Self) -> i32 { (*this).scale_ }
}

impl BaseWithIndexAndDisplacement64Matcher {
    #[inline]
    pub unsafe fn scale(this: *const Self) -> i32 { (*this).scale_ }
}

impl BaseWithIndexAndDisplacement32Matcher {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *mut Node { (*this).base_ }
}

impl BaseWithIndexAndDisplacement64Matcher {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *mut Node { (*this).base_ }
}

impl BaseWithIndexAndDisplacement32Matcher {
    #[inline]
    pub unsafe fn displacement(this: *const Self) -> *mut Node { (*this).displacement_ }
}

impl BaseWithIndexAndDisplacement64Matcher {
    #[inline]
    pub unsafe fn displacement(this: *const Self) -> *mut Node { (*this).displacement_ }
}

impl BaseWithIndexAndDisplacement32Matcher {
    #[inline]
    pub unsafe fn displacement_mode(this: *const Self) -> DisplacementMode { (*this).displacement_mode_ }
}

impl BaseWithIndexAndDisplacement64Matcher {
    #[inline]
    pub unsafe fn displacement_mode(this: *const Self) -> DisplacementMode { (*this).displacement_mode_ }
}

impl BaseWithIndexAndDisplacement32Matcher {
    #[inline]
    pub unsafe fn Initialize(this: *mut Self, node: *mut Node, options: AddressOptions) {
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
        let mut m = rt::room!(Int32AddMatcher);
        Int32AddMatcher::ctor_bool(
            &raw mut m,
            node,
            op_and_AddressOptions_ref_AddressOption(options, address_option::kAllowInputSwap).to_u8() != 0,
        );
        let left: *mut Node = (*Int32BinopMatcher::left(&raw const m.base)).base.base.node();
        let right: *mut Node = (*Int32BinopMatcher::right(&raw const m.base)).base.base.node();
        let mut displacement: *mut Node = std::ptr::null_mut::<Node>();
        let mut base: *mut Node = std::ptr::null_mut::<Node>();
        let mut index: *mut Node = std::ptr::null_mut::<Node>();
        let mut scale_expression: *mut Node = std::ptr::null_mut::<Node>();
        let mut power_of_two_plus_one: bool = false;
        let mut displacement_mode: DisplacementMode = kPositiveDisplacement;
        let mut scale: i32 = 0;
        if Int32AddMatcher::HasIndexInput(&raw const m) && Self::OwnedByAddressingOperand(left) {
            index = Int32AddMatcher::IndexInput(&raw const m);
            scale = Int32AddMatcher::scale(&raw const m);
            scale_expression = left;
            power_of_two_plus_one = Int32AddMatcher::power_of_two_plus_one(&raw const m);
            let mut match_found: bool = false;
            if Node::opcode(right) as i32 == Int32AddMatcher::kSubOpcode as i32 && Self::OwnedByAddressingOperand(right)
            {
                let mut right_matcher = rt::room!(Int32AddMatcher);
                Int32AddMatcher::ctor(&raw mut right_matcher, right);
                if (*Int32BinopMatcher::right(&raw const right_matcher.base)).base.HasResolvedValue() {
                    // (S + (B - D))
                    base = (*Int32BinopMatcher::left(&raw const right_matcher.base)).base.base.node();
                    displacement = (*Int32BinopMatcher::right(&raw const right_matcher.base)).base.base.node();
                    displacement_mode = kNegativeDisplacement;
                    match_found = true;
                }
            }
            if !match_found {
                if Node::opcode(right) as i32 == Int32AddMatcher::kAddOpcode as i32
                    && Self::OwnedByAddressingOperand(right)
                {
                    let mut right_matcher = rt::room!(Int32AddMatcher);
                    Int32AddMatcher::ctor(&raw mut right_matcher, right);
                    if (*Int32BinopMatcher::right(&raw const right_matcher.base)).base.HasResolvedValue() {
                        // (S + (B + D))
                        base = (*Int32BinopMatcher::left(&raw const right_matcher.base)).base.base.node();
                        displacement = (*Int32BinopMatcher::right(&raw const right_matcher.base)).base.base.node();
                    } else {
                        // (S + (B + B))
                        base = right;
                    }
                } else if (*Int32BinopMatcher::right(&raw const m.base)).base.HasResolvedValue() {
                    // (S + D)
                    displacement = right;
                } else {
                    // (S + B)
                    base = right;
                }
            }
        } else {
            let mut match_found: bool = false;
            if Node::opcode(left) as i32 == Int32AddMatcher::kSubOpcode as i32 && Self::OwnedByAddressingOperand(left) {
                let mut left_matcher = rt::room!(Int32AddMatcher);
                Int32AddMatcher::ctor(&raw mut left_matcher, left);
                let left_left: *mut Node = (*Int32BinopMatcher::left(&raw const left_matcher.base)).base.base.node();
                let left_right: *mut Node = (*Int32BinopMatcher::right(&raw const left_matcher.base)).base.base.node();
                if (*Int32BinopMatcher::right(&raw const left_matcher.base)).base.HasResolvedValue() {
                    if Int32AddMatcher::HasIndexInput(&raw const left_matcher)
                        && Self::OwnedByAddressingOperand(left_left)
                    {
                        // ((S - D) + B)
                        index = Int32AddMatcher::IndexInput(&raw const left_matcher);
                        scale = Int32AddMatcher::scale(&raw const left_matcher);
                        scale_expression = left_left;
                        power_of_two_plus_one = Int32AddMatcher::power_of_two_plus_one(&raw const left_matcher);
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
                if Node::opcode(left) as i32 == Int32AddMatcher::kAddOpcode as i32
                    && Self::OwnedByAddressingOperand(left)
                {
                    let mut left_matcher = rt::room!(Int32AddMatcher);
                    Int32AddMatcher::ctor(&raw mut left_matcher, left);
                    let left_left: *mut Node =
                        (*Int32BinopMatcher::left(&raw const left_matcher.base)).base.base.node();
                    let left_right: *mut Node =
                        (*Int32BinopMatcher::right(&raw const left_matcher.base)).base.base.node();
                    if Int32AddMatcher::HasIndexInput(&raw const left_matcher)
                        && Self::OwnedByAddressingOperand(left_left)
                    {
                        if (*Int32BinopMatcher::right(&raw const left_matcher.base)).base.HasResolvedValue() {
                            // ((S + D) + B)
                            index = Int32AddMatcher::IndexInput(&raw const left_matcher);
                            scale = Int32AddMatcher::scale(&raw const left_matcher);
                            scale_expression = left_left;
                            power_of_two_plus_one = Int32AddMatcher::power_of_two_plus_one(&raw const left_matcher);
                            displacement = left_right;
                            base = right;
                        } else if (*Int32BinopMatcher::right(&raw const m.base)).base.HasResolvedValue() {
                            if Node::OwnedBy(left, node) {
                                // ((S + B) + D)
                                index = Int32AddMatcher::IndexInput(&raw const left_matcher);
                                scale = Int32AddMatcher::scale(&raw const left_matcher);
                                scale_expression = left_left;
                                power_of_two_plus_one = Int32AddMatcher::power_of_two_plus_one(&raw const left_matcher);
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
                    } else if (*Int32BinopMatcher::right(&raw const left_matcher.base)).base.HasResolvedValue() {
                        // ((B + D) + B)
                        index = left_left;
                        displacement = left_right;
                        base = right;
                    } else if (*Int32BinopMatcher::right(&raw const m.base)).base.HasResolvedValue() {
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
                } else if (*Int32BinopMatcher::right(&raw const m.base)).base.HasResolvedValue() {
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
            if Node::opcode(displacement) as i32 == IrOpcode::kInt32Constant as i32 {
                if *OpParameter_i32(Node::op(displacement)) == 0 {
                    displacement = std::ptr::null_mut::<Node>();
                }
            } else if *OpParameter_isize(Node::op(displacement)) == 0 {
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
        if op_and_AddressOptions_ref_AddressOption(options, address_option::kAllowScale).op_lnot() && scale != 0 {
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

impl BaseWithIndexAndDisplacement64Matcher {
    #[inline]
    pub unsafe fn Initialize(this: *mut Self, node: *mut Node, options: AddressOptions) {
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
        let mut m = rt::room!(Int64AddMatcher);
        Int64AddMatcher::ctor_bool(
            &raw mut m,
            node,
            op_and_AddressOptions_ref_AddressOption(options, address_option::kAllowInputSwap).to_u8() != 0,
        );
        let left: *mut Node = (*Int64BinopMatcher::left(&raw const m.base)).base.base.node();
        let right: *mut Node = (*Int64BinopMatcher::right(&raw const m.base)).base.base.node();
        let mut displacement: *mut Node = std::ptr::null_mut::<Node>();
        let mut base: *mut Node = std::ptr::null_mut::<Node>();
        let mut index: *mut Node = std::ptr::null_mut::<Node>();
        let mut scale_expression: *mut Node = std::ptr::null_mut::<Node>();
        let mut power_of_two_plus_one: bool = false;
        let mut displacement_mode: DisplacementMode = kPositiveDisplacement;
        let mut scale: i32 = 0;
        if Int64AddMatcher::HasIndexInput(&raw const m) && Self::OwnedByAddressingOperand(left) {
            index = Int64AddMatcher::IndexInput(&raw const m);
            scale = Int64AddMatcher::scale(&raw const m);
            scale_expression = left;
            power_of_two_plus_one = Int64AddMatcher::power_of_two_plus_one(&raw const m);
            let mut match_found: bool = false;
            if Node::opcode(right) as i32 == Int64AddMatcher::kSubOpcode as i32 && Self::OwnedByAddressingOperand(right)
            {
                let mut right_matcher = rt::room!(Int64AddMatcher);
                Int64AddMatcher::ctor(&raw mut right_matcher, right);
                if ValueMatcher_isize_28::HasResolvedValue(
                    Int64BinopMatcher::right(&raw const right_matcher.base) as *const ValueMatcher_isize_28
                ) {
                    // (S + (B - D))
                    base = (*Int64BinopMatcher::left(&raw const right_matcher.base)).base.base.node();
                    displacement = (*Int64BinopMatcher::right(&raw const right_matcher.base)).base.base.node();
                    displacement_mode = kNegativeDisplacement;
                    match_found = true;
                }
            }
            if !match_found {
                if Node::opcode(right) as i32 == Int64AddMatcher::kAddOpcode as i32
                    && Self::OwnedByAddressingOperand(right)
                {
                    let mut right_matcher = rt::room!(Int64AddMatcher);
                    Int64AddMatcher::ctor(&raw mut right_matcher, right);
                    if ValueMatcher_isize_28::HasResolvedValue(
                        Int64BinopMatcher::right(&raw const right_matcher.base) as *const ValueMatcher_isize_28
                    ) {
                        // (S + (B + D))
                        base = (*Int64BinopMatcher::left(&raw const right_matcher.base)).base.base.node();
                        displacement = (*Int64BinopMatcher::right(&raw const right_matcher.base)).base.base.node();
                    } else {
                        // (S + (B + B))
                        base = right;
                    }
                } else if ValueMatcher_isize_28::HasResolvedValue(
                    Int64BinopMatcher::right(&raw const m.base) as *const ValueMatcher_isize_28
                ) {
                    // (S + D)
                    displacement = right;
                } else {
                    // (S + B)
                    base = right;
                }
            }
        } else {
            let mut match_found: bool = false;
            if Node::opcode(left) as i32 == Int64AddMatcher::kSubOpcode as i32 && Self::OwnedByAddressingOperand(left) {
                let mut left_matcher = rt::room!(Int64AddMatcher);
                Int64AddMatcher::ctor(&raw mut left_matcher, left);
                let left_left: *mut Node = (*Int64BinopMatcher::left(&raw const left_matcher.base)).base.base.node();
                let left_right: *mut Node = (*Int64BinopMatcher::right(&raw const left_matcher.base)).base.base.node();
                if ValueMatcher_isize_28::HasResolvedValue(
                    Int64BinopMatcher::right(&raw const left_matcher.base) as *const ValueMatcher_isize_28
                ) {
                    if Int64AddMatcher::HasIndexInput(&raw const left_matcher)
                        && Self::OwnedByAddressingOperand(left_left)
                    {
                        // ((S - D) + B)
                        index = Int64AddMatcher::IndexInput(&raw const left_matcher);
                        scale = Int64AddMatcher::scale(&raw const left_matcher);
                        scale_expression = left_left;
                        power_of_two_plus_one = Int64AddMatcher::power_of_two_plus_one(&raw const left_matcher);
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
                if Node::opcode(left) as i32 == Int64AddMatcher::kAddOpcode as i32
                    && Self::OwnedByAddressingOperand(left)
                {
                    let mut left_matcher = rt::room!(Int64AddMatcher);
                    Int64AddMatcher::ctor(&raw mut left_matcher, left);
                    let left_left: *mut Node =
                        (*Int64BinopMatcher::left(&raw const left_matcher.base)).base.base.node();
                    let left_right: *mut Node =
                        (*Int64BinopMatcher::right(&raw const left_matcher.base)).base.base.node();
                    if Int64AddMatcher::HasIndexInput(&raw const left_matcher)
                        && Self::OwnedByAddressingOperand(left_left)
                    {
                        if ValueMatcher_isize_28::HasResolvedValue(Int64BinopMatcher::right(
                            &raw const left_matcher.base,
                        )
                            as *const ValueMatcher_isize_28)
                        {
                            // ((S + D) + B)
                            index = Int64AddMatcher::IndexInput(&raw const left_matcher);
                            scale = Int64AddMatcher::scale(&raw const left_matcher);
                            scale_expression = left_left;
                            power_of_two_plus_one = Int64AddMatcher::power_of_two_plus_one(&raw const left_matcher);
                            displacement = left_right;
                            base = right;
                        } else if ValueMatcher_isize_28::HasResolvedValue(
                            Int64BinopMatcher::right(&raw const m.base) as *const ValueMatcher_isize_28
                        ) {
                            if Node::OwnedBy(left, node) {
                                // ((S + B) + D)
                                index = Int64AddMatcher::IndexInput(&raw const left_matcher);
                                scale = Int64AddMatcher::scale(&raw const left_matcher);
                                scale_expression = left_left;
                                power_of_two_plus_one = Int64AddMatcher::power_of_two_plus_one(&raw const left_matcher);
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
                    } else if ValueMatcher_isize_28::HasResolvedValue(Int64BinopMatcher::right(
                        &raw const left_matcher.base,
                    )
                        as *const ValueMatcher_isize_28)
                    {
                        // ((B + D) + B)
                        index = left_left;
                        displacement = left_right;
                        base = right;
                    } else if ValueMatcher_isize_28::HasResolvedValue(
                        Int64BinopMatcher::right(&raw const m.base) as *const ValueMatcher_isize_28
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
                } else if ValueMatcher_isize_28::HasResolvedValue(
                    Int64BinopMatcher::right(&raw const m.base) as *const ValueMatcher_isize_28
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
            if Node::opcode(displacement) as i32 == IrOpcode::kInt32Constant as i32 {
                if *OpParameter_i32(Node::op(displacement)) == 0 {
                    displacement = std::ptr::null_mut::<Node>();
                }
            } else if *OpParameter_isize(Node::op(displacement)) == 0 {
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
        if op_and_AddressOptions_ref_AddressOption(options, address_option::kAllowScale).op_lnot() && scale != 0 {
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

impl BaseWithIndexAndDisplacement32Matcher {
    // Warning: When {node} is used by a Add/Sub instruction, this function does
    // not guarantee the Add/Sub will be part of a addressing operand.
    #[inline]
    pub unsafe fn OwnedByAddressingOperand(node: *mut Node) -> bool {
        let range_1 = Node::use_edges(node);
        let mut begin_1: Node_UseEdges_iterator = range_1.begin();
        let end_1: Node_UseEdges_iterator = range_1.end();
        while begin_1.op_ne(end_1) {
            let use_: Edge = begin_1.op_deref();
            let from: *mut Node = use_.from();
            match Node::opcode(from) {
                IrOpcode::kLoad
                | IrOpcode::kLoadImmutable
                | IrOpcode::kTrappingLoad
                | IrOpcode::kLoadTrapOnNull
                | IrOpcode::kInt32Add
                | IrOpcode::kInt64Add => {
                    // Skip addressing uses.
                }
                IrOpcode::kInt32Sub => {
                    // If the subtrahend is not a constant, it is not an addressing use.
                    if Node::opcode(Node::InputAt(from, 1)) as i32 != IrOpcode::kInt32Constant as i32 {
                        return false;
                    }
                }
                IrOpcode::kInt64Sub => {
                    // If the subtrahend is not a constant, it is not an addressing use.
                    if Node::opcode(Node::InputAt(from, 1)) as i32 != IrOpcode::kInt64Constant as i32 {
                        return false;
                    }
                }
                IrOpcode::kStore | IrOpcode::kTrappingStore | IrOpcode::kStoreTrapOnNull => {
                    // If the stored value is this node, it is not an addressing use.
                    if Node::InputAt(from, 2) == node {
                        return false;
                    }
                }
                _ => {
                    // Non-addressing use found.
                    return false;
                }
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
        true
    }
}

impl BaseWithIndexAndDisplacement64Matcher {
    #[inline]
    pub unsafe fn OwnedByAddressingOperand(node: *mut Node) -> bool {
        let range_1 = Node::use_edges(node);
        let mut begin_1: Node_UseEdges_iterator = range_1.begin();
        let end_1: Node_UseEdges_iterator = range_1.end();
        while begin_1.op_ne(end_1) {
            let use_: Edge = begin_1.op_deref();
            let from: *mut Node = use_.from();
            match Node::opcode(from) {
                IrOpcode::kLoad
                | IrOpcode::kLoadImmutable
                | IrOpcode::kTrappingLoad
                | IrOpcode::kLoadTrapOnNull
                | IrOpcode::kInt32Add
                | IrOpcode::kInt64Add => {
                    // Skip addressing uses.
                }
                IrOpcode::kInt32Sub => {
                    // If the subtrahend is not a constant, it is not an addressing use.
                    if Node::opcode(Node::InputAt(from, 1)) as i32 != IrOpcode::kInt32Constant as i32 {
                        return false;
                    }
                }
                IrOpcode::kInt64Sub => {
                    // If the subtrahend is not a constant, it is not an addressing use.
                    if Node::opcode(Node::InputAt(from, 1)) as i32 != IrOpcode::kInt64Constant as i32 {
                        return false;
                    }
                }
                IrOpcode::kStore | IrOpcode::kTrappingStore | IrOpcode::kStoreTrapOnNull => {
                    // If the stored value is this node, it is not an addressing use.
                    if Node::InputAt(from, 2) == node {
                        return false;
                    }
                }
                _ => {
                    // Non-addressing use found.
                    return false;
                }
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
        true
    }
}
