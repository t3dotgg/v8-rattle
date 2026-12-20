// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::opaque::GCEpochTag;
use crate::src::base::strong_alias::{StrongAlias, base_op_eq_T_T_53011};
use crate::src::codegen::tnode::{IntPtrT, TNode};
use crate::src::codegen::x64::register_x64::Register;
use crate::src::objects::fixed_array_base::FixedArrayBase;

#[inline(always)]
pub unsafe fn CmpEQImpl_GCEpoch_ref_GCEpoch_ref(
    lhs: StrongAlias<GCEpochTag, u32>,
    rhs: StrongAlias<GCEpochTag, u32>,
) -> bool {
    base_op_eq_T_T_53011::<GCEpochTag>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Register_ref_Register_ref(lhs: Register, rhs: Register) -> bool { lhs.base.op_eq(rhs.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_1862(lhs: TNode<FixedArrayBase>, rhs: TNode<IntPtrT>) -> bool {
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
