// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::src::base::strong_alias::{GCEpoch, op_eq};
use crate::src::codegen::tnode::{TNode_FixedArrayBase, TNode_IntPtrT};
use crate::src::codegen::x64::register_x64::Register;

#[inline(always)]
pub unsafe fn CmpEQImpl_GCEpoch_ref_GCEpoch_ref(lhs: GCEpoch, rhs: GCEpoch) -> bool { op_eq(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_Register_ref_Register_ref(lhs: Register, rhs: Register) -> bool { lhs.base.op_eq(rhs.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_1862(lhs: TNode_FixedArrayBase, rhs: TNode_IntPtrT) -> bool {
    lhs.to_Node_ptr() == rhs.to_Node_ptr()
}

#[inline(always)]
pub unsafe fn CmpLEImpl_i32_isize(lhs: i32, rhs: isize) -> bool { lhs as isize <= rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_u32_u32(lhs: u32, rhs: u32) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn CmpGTImpl_isize_i32(lhs: isize, rhs: i32) -> bool { lhs > rhs as isize }

#[inline(always)]
pub unsafe fn CmpLTImpl_isize_u32(lhs: isize, rhs: u32) -> bool { lhs < 0 || (lhs as usize) < rhs as usize }

#[inline(always)]
pub unsafe fn CmpLEImpl_isize_u32(lhs: isize, rhs: u32) -> bool { lhs <= 0 || lhs as usize <= rhs as usize }
