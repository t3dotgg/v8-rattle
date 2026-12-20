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
// From third_party/libc++/src/include/__algorithm/copy_n.h, third_party/libc++/src/include/__algorithm/find.h, third_party/libc++/src/include/__algorithm/transform.h, third_party/libc++/src/include/__algorithm/upper_bound.h

use crate::lib::algorithm::{IterOpsClassicAlgPolicy, LessVoid, __copy_n_wrap_iter_ptr, __half_positive};
use crate::lib::functional::__identity;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::type_traits::{__invoke, __invoke_with_3_args};
use crate::test_::shared::copies::lib::string::__constexpr_memchr;

#[inline]
pub unsafe fn copy_n(__first: __wrap_iter<*const i8>, __n: isize, __result: *mut i8) -> *mut i8 {
    let converted = __n;
    __copy_n_wrap_iter_ptr(__first, converted, __result).__out
}

/// trivially equality comparable implementations
#[inline]
pub unsafe fn __find(__first: *mut i8, __last: *mut i8, __value: i8, p4: __identity) -> *mut i8 {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let ret_ = __constexpr_memchr(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn transform(
    mut __first: *mut i8,
    __last: *mut i8,
    mut __result: *mut i8,
    __op: Option<unsafe fn(i8) -> i8>,
) -> *mut i8 {
    while __first != __last {
        *__result = rt::known(__op)(*__first);
        __first = __first.add(1);
        __result = __result.add(1);
    }
    __result
}

#[inline]
pub unsafe fn transform_wrap_iter(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __result: *mut i8,
    __op: Option<unsafe fn(i8) -> i8>,
) -> *mut i8 {
    while !eq_wrap_iter(__first, __last) {
        *__result = rt::known(__op)(*__first.deref());
        __wrap_iter::<*mut i8>::inc(&raw mut __first);
        __result = __result.add(1);
    }
    __result
}

#[inline]
pub unsafe fn __upper_bound(
    mut __first: *const u32,
    __last: *const u32,
    __value: *const u32,
    __comp: *mut LessVoid,
    __proj: *mut __identity,
) -> *const u32 {
    let mut len = IterOpsClassicAlgPolicy::distance(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = IterOpsClassicAlgPolicy::next_mut(__first, half_len);
        if __invoke_with_3_args::<_, _, u32, _, _, _>(*__comp, *__value, *__invoke::<*const u32, _, _, _>(*__proj, mid))
        {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}
