// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__chrono/time_point.h

use crate::lib::__chrono::duration::duration;
use crate::lib::ratio::ratio;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct time_point<_Clock, _Duration> {
    pub __d_: _Duration,
    pub _of: std::marker::PhantomData<_Clock>,
}

impl<_Clock: Copy, const N: isize> time_point<_Clock, duration<i64, ratio<1, N>>> {
    // observer

    #[inline]
    pub unsafe fn time_since_epoch(self) -> duration<i64, ratio<1, N>> { self.__d_ }
}

// duration operator-(time_point x, time_point y);

#[inline]
pub unsafe fn op_sub<_Clock: Copy, const N: isize>(
    __lhs: time_point<_Clock, duration<i64, ratio<1, N>>>,
    __rhs: time_point<_Clock, duration<i64, ratio<1, N>>>,
) -> duration<i64, ratio<1, N>> {
    crate::lib::__chrono::duration::op_sub::<N>(__lhs.time_since_epoch(), __rhs.time_since_epoch())
}
