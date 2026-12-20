// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/operation.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::logging::V8_Fatal;

pub type Operation = u8;
pub mod operation {
    pub const kAdd: u8 = 0;
    pub const kSubtract: u8 = 1;
    pub const kMultiply: u8 = 2;
    pub const kDivide: u8 = 3;
    pub const kModulus: u8 = 4;
    pub const kExponentiate: u8 = 5;
    pub const kBitwiseAnd: u8 = 6;
    pub const kBitwiseOr: u8 = 7;
    pub const kBitwiseXor: u8 = 8;
    pub const kShiftLeft: u8 = 9;
    pub const kShiftRight: u8 = 10;
    pub const kShiftRightLogical: u8 = 11;
    pub const kBitwiseNot: u8 = 12;
    pub const kNegate: u8 = 13;
    pub const kIncrement: u8 = 14;
    pub const kDecrement: u8 = 15;
    pub const kEqual: u8 = 16;
    pub const kStrictEqual: u8 = 17;
    pub const kLessThan: u8 = 18;
    pub const kLessThanOrEqual: u8 = 19;
    pub const kGreaterThan: u8 = 20;
    pub const kGreaterThanOrEqual: u8 = 21;
}

#[inline]
pub unsafe fn IsBitwiseBinaryOperation_0() -> bool {
    match 0 as Operation {
        operation::kBitwiseAnd
        | operation::kBitwiseOr
        | operation::kBitwiseXor
        | operation::kShiftLeft
        | operation::kShiftRight
        | operation::kShiftRightLogical => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn IsBitwiseBinaryOperation_6() -> bool {
    match 6 as Operation {
        operation::kBitwiseAnd
        | operation::kBitwiseOr
        | operation::kBitwiseXor
        | operation::kShiftLeft
        | operation::kShiftRight
        | operation::kShiftRightLogical => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn IsBitwiseBinaryOperation_7() -> bool {
    match 7 as Operation {
        operation::kBitwiseAnd
        | operation::kBitwiseOr
        | operation::kBitwiseXor
        | operation::kShiftLeft
        | operation::kShiftRight
        | operation::kShiftRightLogical => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn IsBitwiseBinaryOperation_8() -> bool {
    match 8 as Operation {
        operation::kBitwiseAnd
        | operation::kBitwiseOr
        | operation::kBitwiseXor
        | operation::kShiftLeft
        | operation::kShiftRight
        | operation::kShiftRightLogical => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn IsBitwiseBinaryOperation_3() -> bool {
    match 3 as Operation {
        operation::kBitwiseAnd
        | operation::kBitwiseOr
        | operation::kBitwiseXor
        | operation::kShiftLeft
        | operation::kShiftRight
        | operation::kShiftRightLogical => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn IsBitwiseBinaryOperation_4() -> bool {
    match 4 as Operation {
        operation::kBitwiseAnd
        | operation::kBitwiseOr
        | operation::kBitwiseXor
        | operation::kShiftLeft
        | operation::kShiftRight
        | operation::kShiftRightLogical => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn IsBitwiseBinaryOperation_2() -> bool {
    match 2 as Operation {
        operation::kBitwiseAnd
        | operation::kBitwiseOr
        | operation::kBitwiseXor
        | operation::kShiftLeft
        | operation::kShiftRight
        | operation::kShiftRightLogical => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn IsBitwiseBinaryOperation_9() -> bool {
    match 9 as Operation {
        operation::kBitwiseAnd
        | operation::kBitwiseOr
        | operation::kBitwiseXor
        | operation::kShiftLeft
        | operation::kShiftRight
        | operation::kShiftRightLogical => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn IsBitwiseBinaryOperation_10() -> bool {
    match 10 as Operation {
        operation::kBitwiseAnd
        | operation::kBitwiseOr
        | operation::kBitwiseXor
        | operation::kShiftLeft
        | operation::kShiftRight
        | operation::kShiftRightLogical => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn IsBitwiseBinaryOperation_11() -> bool {
    match 11 as Operation {
        operation::kBitwiseAnd
        | operation::kBitwiseOr
        | operation::kBitwiseXor
        | operation::kShiftLeft
        | operation::kShiftRight
        | operation::kShiftRightLogical => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn IsBitwiseBinaryOperation_1() -> bool {
    match 1 as Operation {
        operation::kBitwiseAnd
        | operation::kBitwiseOr
        | operation::kBitwiseXor
        | operation::kShiftLeft
        | operation::kShiftRight
        | operation::kShiftRightLogical => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn op_shl(os: *mut ostream, operation: Operation) -> *mut ostream {
    match operation {
        operation::kAdd => return op_shl_char_traits_i8_i8_ptr(os, c"Add".as_ptr()),
        operation::kSubtract => return op_shl_char_traits_i8_i8_ptr(os, c"Subtract".as_ptr()),
        operation::kMultiply => return op_shl_char_traits_i8_i8_ptr(os, c"Multiply".as_ptr()),
        operation::kDivide => return op_shl_char_traits_i8_i8_ptr(os, c"Divide".as_ptr()),
        operation::kModulus => return op_shl_char_traits_i8_i8_ptr(os, c"Modulus".as_ptr()),
        operation::kExponentiate => return op_shl_char_traits_i8_i8_ptr(os, c"Exponentiate".as_ptr()),
        operation::kBitwiseAnd => return op_shl_char_traits_i8_i8_ptr(os, c"BitwiseAnd".as_ptr()),
        operation::kBitwiseOr => return op_shl_char_traits_i8_i8_ptr(os, c"BitwiseOr".as_ptr()),
        operation::kBitwiseXor => return op_shl_char_traits_i8_i8_ptr(os, c"BitwiseXor".as_ptr()),
        operation::kShiftLeft => return op_shl_char_traits_i8_i8_ptr(os, c"ShiftLeft".as_ptr()),
        operation::kShiftRight => return op_shl_char_traits_i8_i8_ptr(os, c"ShiftRight".as_ptr()),
        operation::kShiftRightLogical => return op_shl_char_traits_i8_i8_ptr(os, c"ShiftRightLogical".as_ptr()),
        operation::kBitwiseNot => return op_shl_char_traits_i8_i8_ptr(os, c"BitwiseNot".as_ptr()),
        operation::kNegate => return op_shl_char_traits_i8_i8_ptr(os, c"Negate".as_ptr()),
        operation::kIncrement => return op_shl_char_traits_i8_i8_ptr(os, c"Increment".as_ptr()),
        operation::kDecrement => return op_shl_char_traits_i8_i8_ptr(os, c"Decrement".as_ptr()),
        operation::kEqual => return op_shl_char_traits_i8_i8_ptr(os, c"Equal".as_ptr()),
        operation::kStrictEqual => return op_shl_char_traits_i8_i8_ptr(os, c"StrictEqual".as_ptr()),
        operation::kLessThan => return op_shl_char_traits_i8_i8_ptr(os, c"LessThan".as_ptr()),
        operation::kLessThanOrEqual => return op_shl_char_traits_i8_i8_ptr(os, c"LessThanOrEqual".as_ptr()),
        operation::kGreaterThan => return op_shl_char_traits_i8_i8_ptr(os, c"GreaterThan".as_ptr()),
        operation::kGreaterThanOrEqual => return op_shl_char_traits_i8_i8_ptr(os, c"GreaterThanOrEqual".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}
