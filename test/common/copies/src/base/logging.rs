// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::include::v8_isolate::Isolate;
use crate::src::codegen::machine_type::MachineType;

#[inline(always)]
pub unsafe fn CmpEQImpl_const_Isolate_ptr_Isolate_ptr(lhs: *const Isolate, rhs: *mut Isolate) -> bool {
    lhs == rhs as *const Isolate
}

#[inline(always)]
pub unsafe fn CmpNEImpl_MachineType_ref_MachineType_ref(lhs: MachineType, rhs: MachineType) -> bool { lhs.op_ne(rhs) }

#[inline(always)]
pub unsafe fn CmpGEImpl_usize_u32(lhs: usize, rhs: u32) -> bool { lhs >= rhs as usize }
