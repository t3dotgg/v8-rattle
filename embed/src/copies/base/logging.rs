// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h
// What libv8.so has in another form than src/copies/base/logging.rs, or alone.

use super::*;
use crate::src::base::logging::{CmpEqImpl, CmpLeImpl};

#[inline(always)]
pub unsafe fn cmp_eq_impl_void_2<T: Copy>(lhs: *mut T, rhs: *mut T) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i32(lhs: i32, rhs: i32) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_fn(
    lhs: Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>,
    rhs: Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>,
) -> bool {
    rt::fn_address(lhs) != rt::fn_address(rhs)
}

#[inline(always)]
pub unsafe fn cmp_lt_impl_u16(lhs: u16, rhs: u16) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn cmp_gt_impl_u16_usize(lhs: u16, rhs: usize) -> bool { lhs as usize > rhs }

#[inline(always)]
pub unsafe fn cmp_gt_impl_u16_u16(lhs: u16, rhs: u16) -> bool { lhs > rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_i32_2<Rhs: Copy>(lhs: i32, rhs: Rhs) -> bool
where
    i32: CmpEqImpl<Rhs>,
{
    !<i32 as CmpEqImpl<Rhs>>::cmp_eq_impl(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_u32<Lhs: Copy>(lhs: Lhs, rhs: i32) -> bool
where
    i32: CmpEqImpl<Lhs>,
{
    cmp_ne_impl_i32_2::<Lhs>(rhs, lhs)
}

#[inline(always)]
pub unsafe fn cmp_ge_impl_u32_2<Lhs: Copy>(lhs: Lhs, rhs: i32) -> bool
where
    i32: CmpLeImpl<Lhs>,
{
    <i32 as CmpLeImpl<Lhs>>::cmp_le_impl(rhs, lhs)
}
