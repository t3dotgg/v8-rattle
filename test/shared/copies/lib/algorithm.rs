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
// From third_party/libc++/src/include/__algorithm/copy_n.h, third_party/libc++/src/include/__algorithm/find.h, third_party/libc++/src/include/__algorithm/rotate.h, third_party/libc++/src/include/__algorithm/transform.h, third_party/libc++/src/include/__algorithm/upper_bound.h

use crate::lib::algorithm::{
    IterOpsClassicAlgPolicy, LessVoid, __copy_n_ptr_2, __copy_n_str, __half_positive, __move_backward_ptr_2, __move_ptr,
};
use crate::lib::functional::__identity;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::type_traits::{__invoke_identity, __invoke_u32};
use crate::test_::shared::copies::lib::string::__constexpr_memchr;

#[inline]
pub unsafe fn copy_n_i8(__first: *mut i8, __n: usize, __result: *mut i8) -> *mut i8 {
    let converted = __n;
    __copy_n_ptr_2::<i8>(__first, converted as isize, __result).__out
}

#[inline]
pub unsafe fn copy_n_str(__first: __wrap_iter<*const i8>, __n: isize, __result: *mut i8) -> *mut i8 {
    let converted = __n;
    __copy_n_str::<i8>(__first, converted, __result).__out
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
pub unsafe fn __rotate_left(__first: *mut i8, __last: *mut i8) -> *mut i8 {
    let tmp = *IterOpsClassicAlgPolicy::__iter_move::<i8>(__first);
    let lm1 = __move_ptr::<i8>(IterOpsClassicAlgPolicy::next_ref::<*mut i8>(__first, 1), __last, __first).__out;
    *lm1 = tmp;
    lm1
}

#[inline]
pub unsafe fn __rotate_right(__first: *mut i8, __last: *mut i8) -> *mut i8 {
    let lm1 = IterOpsClassicAlgPolicy::prev::<*mut i8>(__last, 1);
    let tmp = *IterOpsClassicAlgPolicy::__iter_move::<i8>(lm1);
    let fp1 = __move_backward_ptr_2::<i8>(__first, lm1, __last).__out;
    *__first = tmp;
    fp1
}

#[inline]
pub unsafe fn transform_i8_ptr(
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
pub unsafe fn transform_i8_ptr___wrap_iter(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __result: *mut i8,
    __op: Option<unsafe fn(i8) -> i8>,
) -> *mut i8 {
    while !eq_wrap_iter::<i8>(__first, __last) {
        *__result = rt::known(__op)(*__first.deref());
        __wrap_iter::<*mut i8>::inc_2(&raw mut __first);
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
    let mut len = IterOpsClassicAlgPolicy::distance::<*const u32>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = IterOpsClassicAlgPolicy::next_ref::<*const u32>(__first, half_len);
        if __invoke_u32(*__comp, *__value, *__invoke_identity::<*const u32>(*__proj, mid)) {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}
