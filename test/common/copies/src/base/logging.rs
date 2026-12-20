// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::src::codegen::machine_type::MachineType;

#[inline(always)]
pub unsafe fn cmp_eq_impl_f64(lhs: f64, rhs: f64) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_f32(lhs: f32, rhs: f32) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl(lhs: MachineType, rhs: MachineType) -> bool { lhs.op_ne(rhs) }

#[inline(always)]
pub unsafe fn cmp_ge_impl(lhs: usize, rhs: u32) -> bool { lhs >= rhs as usize }
