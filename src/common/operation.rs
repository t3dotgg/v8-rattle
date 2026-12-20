// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/operation.h

use crate::lib::ostream::{basic_ostream, print_str};
use crate::src::base::address_region::PrintOpcode;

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
    pub const fn operation(number: u8) -> Self {
        if !matches!(number, 0..=21) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[inline]
pub unsafe fn is_bitwise_binary_operation<const OPERATION: u8>() -> bool {
    match Operation::operation(OPERATION) {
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
pub unsafe fn print_operation(os: *mut basic_ostream, operation: Operation) -> *mut basic_ostream {
    match operation {
        Operation::Add => print_str(os, c"Add".as_ptr()),
        Operation::Subtract => print_str(os, c"Subtract".as_ptr()),
        Operation::Multiply => print_str(os, c"Multiply".as_ptr()),
        Operation::Divide => print_str(os, c"Divide".as_ptr()),
        Operation::Modulus => print_str(os, c"Modulus".as_ptr()),
        Operation::Exponentiate => print_str(os, c"Exponentiate".as_ptr()),
        Operation::BitwiseAnd => print_str(os, c"BitwiseAnd".as_ptr()),
        Operation::BitwiseOr => print_str(os, c"BitwiseOr".as_ptr()),
        Operation::BitwiseXor => print_str(os, c"BitwiseXor".as_ptr()),
        Operation::ShiftLeft => print_str(os, c"ShiftLeft".as_ptr()),
        Operation::ShiftRight => print_str(os, c"ShiftRight".as_ptr()),
        Operation::ShiftRightLogical => print_str(os, c"ShiftRightLogical".as_ptr()),
        Operation::BitwiseNot => print_str(os, c"BitwiseNot".as_ptr()),
        Operation::Negate => print_str(os, c"Negate".as_ptr()),
        Operation::Increment => print_str(os, c"Increment".as_ptr()),
        Operation::Decrement => print_str(os, c"Decrement".as_ptr()),
        Operation::Equal => print_str(os, c"Equal".as_ptr()),
        Operation::StrictEqual => print_str(os, c"StrictEqual".as_ptr()),
        Operation::LessThan => print_str(os, c"LessThan".as_ptr()),
        Operation::LessThanOrEqual => print_str(os, c"LessThanOrEqual".as_ptr()),
        Operation::GreaterThan => print_str(os, c"GreaterThan".as_ptr()),
        Operation::GreaterThanOrEqual => print_str(os, c"GreaterThanOrEqual".as_ptr()),
    }
}

impl PrintOpcode<Operation> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, operation: Operation) -> Self { print_operation(os, operation) }
}
