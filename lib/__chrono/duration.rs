// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__chrono/duration.h

use crate::lib::__compare::ordering::{partial_ordering, strong_ordering};
use crate::lib::ratio::ratio;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct chrono___duration_cast_0629f<_FromDuration, _ToDuration> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_FromDuration, _ToDuration)>,
}

impl<const N: isize> chrono___duration_cast_0629f<duration<i64, ratio<1, N>>, duration<rt::f80, ratio<1, N>>> {
    #[inline]
    pub unsafe fn call(self, __fd: duration<i64, ratio<1, N>>) -> duration<rt::f80, ratio<1, N>> {
        duration::<rt::f80, ratio<1, N>>::new_rtf80_ref(&rt::f80_from_i64(__fd.count()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct chrono___duration_cast_637e9<_FromDuration, _ToDuration, _Period> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_FromDuration, _ToDuration, _Period)>,
}

pub type __duration_cast_nanoseconds_a620 =
    chrono___duration_cast_637e9<nanoseconds, duration_f64, ratio<1, 1000000000>>;

pub type __duration_cast_nanoseconds_1cde = chrono___duration_cast_637e9<nanoseconds, milliseconds, ratio<1, 1000000>>;

pub type __duration_cast_microseconds_d6a4 = chrono___duration_cast_637e9<microseconds, milliseconds, ratio<1, 1000>>;

impl<const N: isize, const M: isize>
    chrono___duration_cast_637e9<duration<i64, ratio<1, N>>, milliseconds, ratio<1, M>>
{
    #[inline]
    pub unsafe fn call<const K: i64>(self, __fd: duration<i64, ratio<1, N>>) -> milliseconds {
        milliseconds::new(__fd.count() / K)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct chrono___duration_cast_b61ef<_FromDuration, _ToDuration, _Period> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_FromDuration, _ToDuration, _Period)>,
}

pub type __duration_cast_duration_rtf80_1ec1 =
    chrono___duration_cast_b61ef<duration_rtf80, duration_rtf80_micro, ratio<1000000, 1>>;

pub type __duration_cast_duration_rtf80_9368 =
    chrono___duration_cast_b61ef<duration_rtf80, duration_rtf80_milli, ratio<1000, 1>>;

pub type __duration_cast_microseconds_f91a = chrono___duration_cast_b61ef<microseconds, nanoseconds, ratio<1000, 1>>;

pub type __duration_cast_milliseconds_162f = chrono___duration_cast_b61ef<milliseconds, nanoseconds, ratio<1000000, 1>>;

pub type __duration_cast_seconds_nanoseconds_giga_0_1 =
    chrono___duration_cast_b61ef<seconds, nanoseconds, ratio<1000000000, 1>>;

impl<const N: isize> chrono___duration_cast_b61ef<duration_rtf80, duration<rt::f80, ratio<1, N>>, ratio<N, 1>> {
    #[inline]
    pub unsafe fn call_duration_rtf80_ref<const M: i64>(self, __fd: duration_rtf80) -> duration<rt::f80, ratio<1, N>> {
        duration::<rt::f80, ratio<1, N>>::new_rtf80_ref(&rt::f80_mul(__fd.count(), rt::f80_from_i64(M)))
    }
}

impl<const N: isize, const M: isize>
    chrono___duration_cast_b61ef<duration<i64, ratio<1, N>>, nanoseconds, ratio<M, 1>>
{
    #[inline]
    pub unsafe fn call<const K: i64>(self, __fd: duration<i64, ratio<1, N>>) -> nanoseconds {
        nanoseconds::new(__fd.count().wrapping_mul(K))
    }
}

#[inline]
pub unsafe fn duration_cast_duration_rtf80_ref<const N: isize, const M: i64>(
    __fd: duration_rtf80,
) -> duration<rt::f80, ratio<1, N>> {
    rt::zeroed::<chrono___duration_cast_b61ef<duration_rtf80, duration<rt::f80, ratio<1, N>>, ratio<N, 1>>>()
        .call_duration_rtf80_ref::<M>(__fd)
}

#[inline]
pub unsafe fn chrono_duration_cast_T_109_18de3<const N: isize>(
    __fd: duration<i64, ratio<1, N>>,
) -> duration<rt::f80, ratio<1, N>> {
    rt::zeroed::<chrono___duration_cast_0629f<duration<i64, ratio<1, N>>, duration<rt::f80, ratio<1, N>>>>().call(__fd)
}

#[inline]
pub unsafe fn chrono_duration_cast_T_109_ca4b7<const N: isize, const M: isize, const K: i64>(
    __fd: duration<i64, ratio<1, N>>,
) -> nanoseconds {
    rt::zeroed::<chrono___duration_cast_b61ef<duration<i64, ratio<1, N>>, nanoseconds, ratio<M, 1>>>().call::<K>(__fd)
}

#[inline]
pub unsafe fn chrono_duration_cast_T_109_e36d3<const N: isize, const M: isize, const K: i64>(
    __fd: duration<i64, ratio<1, N>>,
) -> milliseconds {
    rt::zeroed::<chrono___duration_cast_637e9<duration<i64, ratio<1, N>>, milliseconds, ratio<1, M>>>().call::<K>(__fd)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct duration_values_i64 {
    pub _empty: u8,
}

impl duration_values_i64 {
    #[inline]
    pub unsafe fn zero() -> i64 { 0 }

    #[inline]
    pub unsafe fn max() -> i64 { i64::MAX }
}

// duration

#[repr(C)]
#[derive(Clone, Copy)]
pub struct duration<_Rep, _Period> {
    pub __rep_: _Rep,
    pub _of: std::marker::PhantomData<_Period>,
}

pub type duration_i128_nano = duration<i128, ratio<1, 1000000000>>;

pub type duration_f64 = duration<f64, ratio<1, 1>>;

pub type duration_rtf80_micro = duration<rt::f80, ratio<1, 1000000>>;

pub type duration_rtf80_milli = duration<rt::f80, ratio<1, 1000>>;

pub type duration_rtf80 = duration<rt::f80, ratio<1, 1>>;

pub type nanoseconds = duration<i64, ratio<1, 1000000000>>;

pub type microseconds = duration<i64, ratio<1, 1000000>>;

pub type milliseconds = duration<i64, ratio<1, 1000>>;

pub type seconds = duration<i64, ratio<1, 1>>;

impl<_Rep: Copy, const N: isize> duration<_Rep, ratio<1, N>> {
    #[inline]
    pub unsafe fn new(__r: _Rep) -> Self { Self { __rep_: __r, _of: std::marker::PhantomData } }

    // observer

    #[inline]
    pub unsafe fn count(self) -> _Rep { self.__rep_ }
}

impl<const N: isize> duration<rt::f80, ratio<1, N>> {
    #[inline]
    pub unsafe fn new_rtf80_ref(__r: *const rt::f80) -> Self { Self { __rep_: *__r, _of: std::marker::PhantomData } }

    /// conversions
    #[inline]
    pub unsafe fn new_duration_rtf80_ref<const M: i64>(__d: duration_rtf80) -> Self {
        Self { __rep_: duration_cast_duration_rtf80_ref::<N, M>(__d).count(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn chrono_new_T_227_0be39(__d: duration<i64, ratio<1, N>>) -> Self {
        Self { __rep_: chrono_duration_cast_T_109_18de3::<N>(__d).count(), _of: std::marker::PhantomData }
    }
}

impl<const N: isize> duration<i64, ratio<1, N>> {
    #[inline]
    pub unsafe fn new_i32_ref(__r: i32) -> Self { Self { __rep_: __r as i64, _of: std::marker::PhantomData } }

    // special values

    #[inline]
    pub unsafe fn zero() -> Self { Self::new(duration_values_i64::zero()) }
}

impl nanoseconds {
    #[inline]
    pub unsafe fn chrono_new_T_227_ee2b1<const N: isize, const M: isize, const K: i64>(
        __d: duration<i64, ratio<1, N>>,
    ) -> Self {
        Self { __rep_: chrono_duration_cast_T_109_ca4b7::<N, M, K>(__d).count(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__rep_ = (*this).__rep_.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn max() -> Self { Self::new(duration_values_i64::max()) }
}

#[inline]
pub unsafe fn op_cmp<const N: isize>(
    __lhs: duration<i64, ratio<1, N>>,
    __rhs: duration<i64, ratio<1, N>>,
) -> strong_ordering {
    let l_1 = __lhs.count();
    let r_2 = __rhs.count();
    if l_1 < r_2 {
        strong_ordering::less
    } else if l_1 > r_2 {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_nanoseconds_ref<const N: isize, const M: isize, const K: i64>(
    __lhs: nanoseconds,
    __rhs: duration<i64, ratio<1, N>>,
) -> strong_ordering {
    let l_1 = __lhs.count();
    let r_2 = nanoseconds::chrono_new_T_227_ee2b1::<N, M, K>(__rhs).count();
    if l_1 < r_2 {
        strong_ordering::less
    } else if l_1 > r_2 {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_duration_rtf80_ref<const N: isize, const M: i64>(
    __lhs: duration<i64, ratio<1, N>>,
    __rhs: duration_rtf80,
) -> partial_ordering {
    let l_1 = duration::<rt::f80, ratio<1, N>>::chrono_new_T_227_0be39(__lhs).count();
    let r_2 = duration::<rt::f80, ratio<1, N>>::new_duration_rtf80_ref::<M>(__rhs).count();
    if rt::f80_lt(l_1, r_2) {
        partial_ordering::less
    } else if rt::f80_lt(r_2, l_1) {
        partial_ordering::greater
    } else if rt::f80_eq(l_1, r_2) {
        partial_ordering::equivalent
    } else {
        partial_ordering::unordered
    }
}

// Duration -

#[inline]
pub unsafe fn op_sub<const N: isize>(
    __lhs: duration<i64, ratio<1, N>>,
    __rhs: duration<i64, ratio<1, N>>,
) -> duration<i64, ratio<1, N>> {
    duration::<i64, ratio<1, N>>::new(__lhs.count().wrapping_sub(__rhs.count()))
}
