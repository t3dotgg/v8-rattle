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
use crate::src::base::once::CallOnceClosureVoid;

#[inline]
pub unsafe fn __invoke_call_once_closure_2(__args: Ptr<CallOnceClosureVoid>) { __args.call(); }

#[inline]
pub unsafe fn __invoke_find_generic_closure_fn(
    __args: Ptr<FindGenericClosureFnPtr>,
    __args_2: Option<unsafe extern "C" fn(*mut Isolate)>,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_identity_fn(
    __args: __identity,
    __args_2: Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>,
) -> Ptr<Option<unsafe extern "C" fn(*mut Isolate)>> {
    __args.call_fn(__args_2)
}

rt::forward!(Ptr<CallOnceClosureCodeRange> as Invoke<Ptr<CallOnceClosureCodeRange>>: __invoke(__args: Self) = crate::src::copies::lib::type_traits::__invoke_call_once_closure_2);

rt::forward!(Ptr<CallOnceClosureVoid> as Invoke<Ptr<CallOnceClosureVoid>>: __invoke(__args: Self) = __invoke_call_once_closure_2);
