//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_range.h

use crate::lib::__algorithm::unwrap_iter::{
    __Cr___rewrap_iter_T_T_75_2e6a1, __Cr___rewrap_iter_T_T_75_3dc93, __Cr___rewrap_iter_T_T_75_4682f,
    __Cr___rewrap_iter_T_T_75_b84a3, __Cr___rewrap_iter_T_T_75_fbe6d, __Cr___unwrap_iter_T_62_4b333,
    __Cr___unwrap_iter_T_62_5a597, __Cr___unwrap_iter_T_62_94129,
};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__utility::pair::pair;

// __unwrap_range and __rewrap_range are used to unwrap ranges which may have different iterator and sentinel types.
// __unwrap_iter and __rewrap_iter don't work for this, because they assume that the iterator and sentinel have
// the same type. __unwrap_range tries to get two iterators and then forward to __unwrap_iter.

#[inline]
pub unsafe fn __Cr___unwrap_range_T_T_35_8c377<_Iter: Copy>(__first: _Iter, __last: _Iter) -> pair<_Iter, _Iter> {
    pair::<_Iter, _Iter>::__Cr_new_T_T_155_a811d(
        __Cr___unwrap_iter_T_62_5a597::<_Iter>(__first),
        __Cr___unwrap_iter_T_62_5a597::<_Iter>(__last),
    )
}

#[inline]
pub unsafe fn __Cr___unwrap_range_T_T_35_8a49b<_Iter: Copy>(__first: _Iter, __last: _Iter) -> pair<_Iter, _Iter> {
    pair::<_Iter, _Iter>::__Cr_new_T_T_155_a811d(
        __Cr___unwrap_iter_T_62_4b333::<_Iter>(__first),
        __Cr___unwrap_iter_T_62_4b333::<_Iter>(__last),
    )
}

#[inline]
pub unsafe fn __Cr___unwrap_range_T_T_35_4158b<T: Copy>(__first: __wrap_iter<T>, __last: __wrap_iter<T>) -> pair<T, T> {
    pair::<T, T>::__Cr_new_T_T_155_a811d(
        __Cr___unwrap_iter_T_62_94129::<T>(__first),
        __Cr___unwrap_iter_T_62_94129::<T>(__last),
    )
}

#[inline]
pub unsafe fn __Cr___rewrap_range_T_T_46_1c8f7<T: Copy>(__orig_iter: *mut T, __iter: *mut T) -> *mut T {
    __Cr___rewrap_iter_T_T_75_3dc93::<T>(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __Cr___rewrap_range_T_T_46_45445<T: Copy>(__orig_iter: *const T, __iter: *const T) -> *const T {
    __Cr___rewrap_iter_T_T_75_fbe6d::<T>(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __Cr___rewrap_range_T_T_46_974fb<_Sent: Copy>(__orig_iter: _Sent, __iter: _Sent) -> _Sent {
    __Cr___rewrap_iter_T_T_75_2e6a1::<_Sent>(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __Cr___rewrap_range_T_T_46_4586f<T: Copy>(
    __orig_iter: __wrap_iter<*mut T>,
    __iter: *mut T,
) -> __wrap_iter<*mut T> {
    __Cr___rewrap_iter_T_T_75_b84a3::<T>(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __Cr___rewrap_range_T_T_46_6ca5d<T: Copy>(
    __orig_iter: __wrap_iter<*const T>,
    __iter: *const T,
) -> __wrap_iter<*const T> {
    __Cr___rewrap_iter_T_T_75_4682f::<T>(__orig_iter, __iter)
}
