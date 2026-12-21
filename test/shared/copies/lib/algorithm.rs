//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_n.h, third_party/libc++/src/include/__algorithm/transform.h, third_party/libc++/src/include/__algorithm/upper_bound.h

use crate::lib::algorithm::{LessVoid, __copy_n_wrap_iter_wrap_iter, upper_bound_2};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn copy_n(__first: __wrap_iter<Ptr<i8>>, __n: isize, __result: Ptr<i8>) -> Ptr<i8> {
    let converted = __n;
    __copy_n_wrap_iter_wrap_iter::<_, _, i8>(__first, converted, __result).__out
}

#[inline]
pub unsafe fn transform(
    mut __first: Ptr<i8>,
    __last: Ptr<i8>,
    mut __result: Ptr<i8>,
    __op: Option<unsafe fn(i8) -> i8>,
) -> Ptr<i8> {
    while __first != __last {
        *__result.m() = rt::known(__op)(*__first);
        __first = __first.add(1);
        __result = __result.add(1);
    }
    __result
}

#[inline]
pub unsafe fn transform_wrap_iter(
    __first: __wrap_iter<Ptr<i8>>,
    __last: __wrap_iter<Ptr<i8>>,
    mut __result: Ptr<i8>,
    __op: Option<unsafe fn(i8) -> i8>,
) -> Ptr<i8> {
    while !eq_wrap_iter(__first, __last) {
        *__result.m() = rt::known(__op)(*__first.deref());
        __first.inc();
        __result = __result.add(1);
    }
    __result
}

#[inline]
pub unsafe fn upper_bound(__first: Ptr<u32>, __last: Ptr<u32>, __value: Ptr<u32>) -> Ptr<u32> {
    upper_bound_2::<_, _, LessVoid>(__first, __last, __value, rt::zeroed!(LessVoid))
}
