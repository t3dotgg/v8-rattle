//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/integral_constant.h, third_party/libc++/src/include/__type_traits/invoke.h, third_party/libc++/src/include/__type_traits/is_same.h, third_party/libc++/src/include/__type_traits/make_transparent.h, third_party/libc++/src/include/__type_traits/make_unsigned.h, third_party/libc++/src/include/__type_traits/type_list.h
// What libv8.so has in another form than lib/type_traits.rs, or alone.

use super::*;
use crate::lib::algorithm::FindGenericClosureFnPtr;
use crate::lib::functional::__identity;

#[inline]
pub unsafe fn __invoke_find_generic_closure_fn(
    __args: *mut FindGenericClosureFnPtr,
    __args_2: Option<unsafe extern "C" fn(*mut Isolate)>,
) -> bool {
    FindGenericClosureFnPtr::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_identity(
    __args: __identity,
    __args_2: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
    __args.call_fn(__args_2)
}
