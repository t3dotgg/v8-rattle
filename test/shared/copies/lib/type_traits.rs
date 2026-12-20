// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/invoke.h, third_party/libc++/src/include/__type_traits/make_unsigned.h

use crate::lib::variant::monostate;
use crate::test_::shared::copies::lib::format::{HandleReplacementFieldClosure, SubstituteArgIdClosure};

#[inline]
pub unsafe fn __invoke_rtf80_handle_replacement_field_closure(
    __args: *mut HandleReplacementFieldClosure,
    __args_2: *mut rt::f80,
) {
    HandleReplacementFieldClosure::call_rtf80(__args, *__args_2);
}

#[inline]
pub unsafe fn __invoke_i32(__args: *mut SubstituteArgIdClosure, __args_2: i32) -> u32 {
    SubstituteArgIdClosure::call_i32(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_rtf80_substitute_arg_id_closure(
    __args: *mut SubstituteArgIdClosure,
    __args_2: *mut rt::f80,
) -> u32 {
    SubstituteArgIdClosure::call::<rt::f80>(__args, *__args_2)
}

#[inline]
pub unsafe fn __invoke_i64(__args: *mut SubstituteArgIdClosure, __args_2: i64) -> u32 {
    SubstituteArgIdClosure::call_i64(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_monostate(__args: *mut SubstituteArgIdClosure, __args_2: monostate) -> u32 {
    SubstituteArgIdClosure::call_monostate(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_u32(__args: *mut SubstituteArgIdClosure, __args_2: u32) -> u32 {
    SubstituteArgIdClosure::call_u32(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_u64(__args: *mut SubstituteArgIdClosure, __args_2: u64) -> u32 {
    SubstituteArgIdClosure::call_u64(__args, __args_2)
}

#[inline]
pub unsafe fn __to_unsigned_like(__x: i128) -> u128 { __x as u128 }
