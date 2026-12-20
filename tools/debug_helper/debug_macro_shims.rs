// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/debug_helper/debug-macro-shims.h

use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::objects::tagged::Tagged_Smi;
use crate::tools::debug_helper::debug_helper::{MemoryAccessResult, memory_access_result};
use crate::tools::debug_helper::debug_helper_internal::{Value_i32, Value_isize, Value_usize};

#[inline]
pub unsafe fn ChangeInt32ToIntPtr(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    i: i32,
) -> Value_isize {
    Value_isize { validity: memory_access_result::kOk, value: i as isize }
}

#[inline]
pub unsafe fn ChangeUint32ToWord(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    u: u32,
) -> Value_usize {
    Value_usize { validity: memory_access_result::kOk, value: u as usize }
}

#[inline]
pub unsafe fn IntPtrMul(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    a: isize,
    b: isize,
) -> Value_isize {
    Value_isize { validity: memory_access_result::kOk, value: a.wrapping_mul(b) }
}

#[inline]
pub unsafe fn Signed(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    u: usize,
) -> Value_isize {
    Value_isize { validity: memory_access_result::kOk, value: u as isize }
}

#[inline]
pub unsafe fn SmiUntag(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    s_t: usize,
) -> Value_i32 {
    let s = Tagged_Smi::new_usize(s_t);
    Value_i32 { validity: memory_access_result::kOk, value: s.value() }
}

#[inline]
pub unsafe fn ConstexprIntegerLiteralToIntptr(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    i: IntegerLiteral,
) -> isize {
    i.To_isize()
}
