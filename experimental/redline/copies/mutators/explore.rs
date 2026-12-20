// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/mutators/explore.cc

use crate::experimental::redline::core_::builder::BuilderSlot;
use crate::experimental::redline::fast::ast::{
    BinaryOp, LogicalOp, Statement, UnaryOp, operator_text, operator_text_binary_op, operator_text_logical_op,
};
use crate::experimental::redline::mutators::explore::ExploreMutatorMutateClosure;
use crate::lib::string::{basic_string, eq_str};
use crate::lib::utility::pair;

pub unsafe fn op_from_text_binary_op(
    text: *const basic_string<i8>,
    out: *mut BinaryOp,
    first: BinaryOp,
    last: BinaryOp,
) -> bool {
    let mut i = first as i32;
    while i <= last as i32 {
        let op = BinaryOp::binary_op(i as u8);
        if eq_str(text, operator_text_binary_op(op)) {
            *out = op;
            return true;
        }
        i += 1;
    }
    false
}

pub unsafe fn op_from_text_logical_op(
    text: *const basic_string<i8>,
    out: *mut LogicalOp,
    first: LogicalOp,
    last: LogicalOp,
) -> bool {
    let mut i = first as i32;
    while i <= last as i32 {
        let op = LogicalOp::logical_op(i as u8);
        if eq_str(text, operator_text_logical_op(op)) {
            *out = op;
            return true;
        }
        i += 1;
    }
    false
}

pub unsafe fn op_from_text_unary_op(
    text: *const basic_string<i8>,
    out: *mut UnaryOp,
    first: UnaryOp,
    last: UnaryOp,
) -> bool {
    let mut i = first as i32;
    while i <= last as i32 {
        let op = UnaryOp::unary_op(i as u8);
        if eq_str(text, operator_text(op)) {
            *out = op;
            return true;
        }
        i += 1;
    }
    false
}

impl ExploreMutatorMutateClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        x: *const pair<BuilderSlot, *mut Statement>,
        y: *const pair<BuilderSlot, *mut Statement>,
    ) -> bool {
        (*x).first.index > (*y).first.index
    }
}
