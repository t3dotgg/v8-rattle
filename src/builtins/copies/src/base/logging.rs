// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::opaque::GCEpochTag;
use crate::src::base::strong_alias::{StrongAlias, eq_2};
use crate::src::codegen::tnode::{IntPtrT, TNode};
use crate::src::codegen::x64::register_x64::Register;
use crate::src::objects::fixed_array_base::FixedArrayBase;

#[inline(always)]
pub unsafe fn cmp_eq_impl(lhs: StrongAlias<GCEpochTag, u32>, rhs: StrongAlias<GCEpochTag, u32>) -> bool {
    eq_2::<GCEpochTag>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_register(lhs: Register, rhs: Register) -> bool { lhs.base.eq(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_fixed_array_base(lhs: TNode<FixedArrayBase>, rhs: TNode<IntPtrT>) -> bool {
    lhs.to_node_ptr() == rhs.to_node_ptr()
}

#[inline(always)]
pub unsafe fn cmp_le_impl(lhs: i32, rhs: isize) -> bool { lhs as isize <= rhs }

#[inline(always)]
pub unsafe fn cmp_ge_impl(lhs: u32, rhs: u32) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn cmp_gt_impl(lhs: isize, rhs: i32) -> bool { lhs > rhs as isize }

#[inline(always)]
pub unsafe fn cmp_lt_impl(lhs: isize, rhs: u32) -> bool { lhs < 0 || (lhs as usize) < rhs as usize }

#[inline(always)]
pub unsafe fn cmp_le_impl_isize(lhs: isize, rhs: u32) -> bool { lhs <= 0 || lhs as usize <= rhs as usize }
