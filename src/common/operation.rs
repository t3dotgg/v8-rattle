// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/operation.h

use crate::lib::ostream::{ostream, print_str};
use crate::src::compiler::operator::OpShl;
use rt::{Place as _, Ptr, Text as _};

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulus,
    Exponentiate,
    BitwiseAnd,
    BitwiseOr,
    BitwiseXor,
    ShiftLeft,
    ShiftRight,
    ShiftRightLogical,
    BitwiseNot,
    Negate,
    Increment,
    Decrement,
    Equal,
    StrictEqual,
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,
}

impl Operation {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::GreaterThanOrEqual as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[inline]
pub unsafe fn is_bitwise_binary_operation<const OPERATION: u8>() -> bool {
    match Operation::from_raw(OPERATION) {
        Operation::BitwiseAnd
        | Operation::BitwiseOr
        | Operation::BitwiseXor
        | Operation::ShiftLeft
        | Operation::ShiftRight
        | Operation::ShiftRightLogical => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn print_operation(os: Ptr<ostream>, operation: Operation) -> Ptr<ostream> {
    match operation {
        Operation::Add => print_str(os, c"Add".p()),
        Operation::Subtract => print_str(os, c"Subtract".p()),
        Operation::Multiply => print_str(os, c"Multiply".p()),
        Operation::Divide => print_str(os, c"Divide".p()),
        Operation::Modulus => print_str(os, c"Modulus".p()),
        Operation::Exponentiate => print_str(os, c"Exponentiate".p()),
        Operation::BitwiseAnd => print_str(os, c"BitwiseAnd".p()),
        Operation::BitwiseOr => print_str(os, c"BitwiseOr".p()),
        Operation::BitwiseXor => print_str(os, c"BitwiseXor".p()),
        Operation::ShiftLeft => print_str(os, c"ShiftLeft".p()),
        Operation::ShiftRight => print_str(os, c"ShiftRight".p()),
        Operation::ShiftRightLogical => print_str(os, c"ShiftRightLogical".p()),
        Operation::BitwiseNot => print_str(os, c"BitwiseNot".p()),
        Operation::Negate => print_str(os, c"Negate".p()),
        Operation::Increment => print_str(os, c"Increment".p()),
        Operation::Decrement => print_str(os, c"Decrement".p()),
        Operation::Equal => print_str(os, c"Equal".p()),
        Operation::StrictEqual => print_str(os, c"StrictEqual".p()),
        Operation::LessThan => print_str(os, c"LessThan".p()),
        Operation::LessThanOrEqual => print_str(os, c"LessThanOrEqual".p()),
        Operation::GreaterThan => print_str(os, c"GreaterThan".p()),
        Operation::GreaterThanOrEqual => print_str(os, c"GreaterThanOrEqual".p()),
    }
}

rt::forward!(Ptr<ostream> as OpShl<Operation>: op_shl(os: Self, operation: Operation) -> Self = print_operation);
