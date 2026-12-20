// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__chrono/duration.h, third_party/libc++/src/include/__chrono/file_clock.h, third_party/libc++/src/include/__chrono/steady_clock.h, third_party/libc++/src/include/__chrono/system_clock.h, third_party/libc++/src/include/__chrono/time_point.h

use crate::lib::compare::{partial_ordering, strong_ordering};
use crate::lib::ratio::ratio;
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::copies::lib::chrono;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DurationCastRatio_2<_FromDuration, _ToDuration> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_FromDuration, _ToDuration)>,
}

impl<const N: isize> DurationCastRatio_2<duration<i64, ratio<1, N>>, duration<rt::f80, ratio<1, N>>> {
    #[inline]
    pub unsafe fn call(self, __fd: duration<i64, ratio<1, N>>) -> duration<rt::f80, ratio<1, N>> {
        duration::<rt::f80, ratio<1, N>>::from_rtf80(&rt::f80_from_i64(__fd.count()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DurationCastRatio<_FromDuration, _ToDuration, _Period = ratio<1, 1000000000>> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_FromDuration, _ToDuration, _Period)>,
}

pub type DurationCastMicro = DurationCastRatio<DurationI64Nano, DurationI64Milli, ratio<1, 1000000>>;

pub type DurationCastMilli = DurationCastRatio<DurationI64Micro, DurationI64Milli, ratio<1, 1000>>;

impl<const N: isize, const M: isize> DurationCastRatio<duration<i64, ratio<1, N>>, DurationI64Milli, ratio<1, M>> {
    #[inline]
    pub unsafe fn call<const K: i64>(self, __fd: duration<i64, ratio<1, N>>) -> DurationI64Milli {
        DurationI64Milli::new(__fd.count() / K)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __duration_cast<_FromDuration, _ToDuration, _Period> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_FromDuration, _ToDuration, _Period)>,
}

pub type DurationCastMegaRtf80 = __duration_cast<DurationRtf80Ratio, DurationRtf80Micro, ratio<1000000>>;

pub type DurationCastKiloRtf80 = __duration_cast<DurationRtf80Ratio, DurationRtf80Milli, ratio<1000>>;

pub type DurationCastKiloMicroseconds = __duration_cast<DurationI64Micro, DurationI64Nano, ratio<1000>>;

pub type DurationCastMegaMilliseconds = __duration_cast<DurationI64Milli, DurationI64Nano, ratio<1000000>>;

pub type DurationCastGiga = __duration_cast<DurationI64Ratio, DurationI64Nano, ratio<1000000000>>;

impl<const N: isize> __duration_cast<DurationRtf80Ratio, duration<rt::f80, ratio<1, N>>, ratio<N>> {
    #[inline]
    pub unsafe fn call_rtf80<const M: i64>(self, __fd: DurationRtf80Ratio) -> duration<rt::f80, ratio<1, N>> {
        duration::<rt::f80, ratio<1, N>>::from_rtf80(&rt::f80_mul(__fd.count(), rt::f80_from_i64(M)))
    }
}

impl<const N: isize, const M: isize> __duration_cast<duration<i64, ratio<1, N>>, DurationI64Nano, ratio<M>> {
    #[inline]
    pub unsafe fn call<const K: i64>(self, __fd: duration<i64, ratio<1, N>>) -> DurationI64Nano {
        DurationI64Nano::new(__fd.count().wrapping_mul(K))
    }
}

pub trait DurationCast<T, const N: isize, _ToDuration, const M: isize, const K: i64>: Sized {
    unsafe fn duration_cast(__fd: Self) -> _ToDuration;
}

#[inline]
pub unsafe fn duration_cast_rtf80_rtf80<const N: isize, const M: i64>(
    __fd: DurationRtf80Ratio,
) -> duration<rt::f80, ratio<1, N>> {
    rt::zeroed::<__duration_cast<DurationRtf80Ratio, duration<rt::f80, ratio<1, N>>, ratio<N>>>().call_rtf80::<M>(__fd)
}

#[inline]
pub unsafe fn duration_cast_rtf80_i64<const N: isize>(
    __fd: duration<i64, ratio<1, N>>,
) -> duration<rt::f80, ratio<1, N>> {
    rt::zeroed::<DurationCastRatio_2<duration<i64, ratio<1, N>>, duration<rt::f80, ratio<1, N>>>>().call(__fd)
}

#[inline]
pub unsafe fn duration_cast<const N: isize, const M: isize, const K: i64>(
    __fd: duration<i64, ratio<1, N>>,
) -> DurationI64Nano {
    rt::zeroed::<__duration_cast<duration<i64, ratio<1, N>>, DurationI64Nano, ratio<M>>>().call::<K>(__fd)
}

#[inline]
pub unsafe fn duration_cast_milliseconds<const N: isize, const M: isize, const K: i64>(
    __fd: duration<i64, ratio<1, N>>,
) -> DurationI64Milli {
    rt::zeroed::<DurationCastRatio<duration<i64, ratio<1, N>>, DurationI64Milli, ratio<1, M>>>().call::<K>(__fd)
}

#[cfg(feature = "benchmarks")]
impl DurationCast<f64, 1, DurationF64, 0, 0> for DurationI64Nano {
    #[inline(always)]
    unsafe fn duration_cast(__fd: Self) -> DurationF64 { chrono::duration_cast(__fd) }
}

impl<const N: isize, const M: i64> DurationCast<rt::f80, N, duration<rt::f80, ratio<1, N>>, 0, M>
    for DurationRtf80Ratio
{
    #[inline(always)]
    unsafe fn duration_cast(__fd: Self) -> duration<rt::f80, ratio<1, N>> { duration_cast_rtf80_rtf80::<N, M>(__fd) }
}

impl<const N: isize> DurationCast<rt::f80, N, duration<rt::f80, ratio<1, N>>, 0, 0> for duration<i64, ratio<1, N>> {
    #[inline(always)]
    unsafe fn duration_cast(__fd: Self) -> duration<rt::f80, ratio<1, N>> { duration_cast_rtf80_i64::<N>(__fd) }
}

impl<const N: isize, const M: isize, const K: i64> DurationCast<i64, 1000000000, DurationI64Nano, M, K>
    for duration<i64, ratio<1, N>>
{
    #[inline(always)]
    unsafe fn duration_cast(__fd: Self) -> DurationI64Nano { duration_cast::<N, M, K>(__fd) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct duration_values {
    pub _empty: u8,
}

impl duration_values {
    #[inline]
    pub unsafe fn zero() -> i64 { 0 }

    #[inline]
    pub unsafe fn max() -> i64 { i64::MAX }
}

// duration

#[repr(C)]
#[derive(Clone, Copy)]
pub struct duration<_Rep, _Period> {
    pub __rep: _Rep,
    pub _of: std::marker::PhantomData<_Period>,
}

pub type DurationI128 = duration<i128, ratio<1, 1000000000>>;

pub type DurationF64 = duration<f64, ratio<1>>;

pub type DurationRtf80Micro = duration<rt::f80, ratio<1, 1000000>>;

pub type DurationRtf80Milli = duration<rt::f80, ratio<1, 1000>>;

pub type DurationRtf80Ratio = duration<rt::f80, ratio<1>>;

pub type DurationI64Nano = duration<i64, ratio<1, 1000000000>>;

pub type DurationI64Micro = duration<i64, ratio<1, 1000000>>;

pub type DurationI64Milli = duration<i64, ratio<1, 1000>>;

pub type DurationI64Ratio = duration<i64, ratio<1>>;

impl<_Rep: Copy, const N: isize> duration<_Rep, ratio<1, N>> {
    #[inline]
    pub unsafe fn new(__r: _Rep) -> Self { Self { __rep: __r, _of: std::marker::PhantomData } }

    /// conversions
    #[inline]
    pub unsafe fn from_0<_Rep2: Copy, const M: isize, const K: isize, const L: i64>(
        __d: duration<_Rep2, ratio<1, M>>,
    ) -> Self
    where
        duration<_Rep2, ratio<1, M>>: DurationCast<_Rep, N, Self, K, L>,
    {
        Self {
            __rep: <duration<_Rep2, ratio<1, M>> as DurationCast<_Rep, N, Self, K, L>>::duration_cast(__d).count(),
            _of: std::marker::PhantomData,
        }
    }

    // observer

    #[inline]
    pub unsafe fn count(self) -> _Rep { self.__rep }
}

impl<const N: isize> duration<rt::f80, ratio<1, N>> {
    #[inline]
    pub unsafe fn from_rtf80(__r: *const rt::f80) -> Self { Self { __rep: *__r, _of: std::marker::PhantomData } }
}

impl<const N: isize> duration<i64, ratio<1, N>> {
    #[inline]
    pub unsafe fn from_i32(__r: i32) -> Self { Self { __rep: __r as i64, _of: std::marker::PhantomData } }

    // special values

    #[inline]
    pub unsafe fn zero() -> Self { Self::new(duration_values::zero()) }
}

impl DurationI64Nano {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).__rep = (*this).__rep.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn max() -> Self { Self::new(duration_values::max()) }
}

#[inline]
pub unsafe fn cmp<const N: isize>(
    __lhs: duration<i64, ratio<1, N>>,
    __rhs: duration<i64, ratio<1, N>>,
) -> strong_ordering {
    let l = __lhs.count();
    let r = __rhs.count();
    if l < r {
        strong_ordering::LESS
    } else if l > r {
        strong_ordering::GREATER
    } else {
        strong_ordering::EQUAL
    }
}

#[inline]
pub unsafe fn cmp_nano<const N: isize, const M: isize, const K: i64>(
    __lhs: DurationI64Nano,
    __rhs: duration<i64, ratio<1, N>>,
) -> strong_ordering {
    let l = __lhs.count();
    let r = DurationI64Nano::from_0::<i64, N, M, K>(__rhs).count();
    if l < r {
        strong_ordering::LESS
    } else if l > r {
        strong_ordering::GREATER
    } else {
        strong_ordering::EQUAL
    }
}

#[inline]
pub unsafe fn cmp_ratio<const N: isize, const M: i64>(
    __lhs: duration<i64, ratio<1, N>>,
    __rhs: DurationRtf80Ratio,
) -> partial_ordering {
    let l = duration::<rt::f80, ratio<1, N>>::from_0::<i64, N, 0, 0>(__lhs).count();
    let r = duration::<rt::f80, ratio<1, N>>::from_0::<rt::f80, 1, 0, M>(__rhs).count();
    if rt::f80_lt(l, r) {
        partial_ordering::LESS
    } else if rt::f80_lt(r, l) {
        partial_ordering::GREATER
    } else if rt::f80_eq(l, r) {
        partial_ordering::EQUIVALENT
    } else {
        partial_ordering::UNORDERED
    }
}

// Duration -

#[inline]
pub unsafe fn sub<const N: isize>(
    __lhs: duration<i64, ratio<1, N>>,
    __rhs: duration<i64, ratio<1, N>>,
) -> duration<i64, ratio<1, N>> {
    duration::<i64, ratio<1, N>>::new(__lhs.count().wrapping_sub(__rhs.count()))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilesystemClock {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct steady_clock {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct system_clock {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct time_point<_Clock, _Duration> {
    pub __d: _Duration,
    pub _of: std::marker::PhantomData<_Clock>,
}

impl<_Clock: Copy, const N: isize> time_point<_Clock, duration<i64, ratio<1, N>>> {
    // observer

    #[inline]
    pub unsafe fn time_since_epoch(self) -> duration<i64, ratio<1, N>> { self.__d }
}

// duration operator-(time_point x, time_point y);

#[inline]
pub unsafe fn sub_time_point<_Clock: Copy, const N: isize>(
    __lhs: time_point<_Clock, duration<i64, ratio<1, N>>>,
    __rhs: time_point<_Clock, duration<i64, ratio<1, N>>>,
) -> duration<i64, ratio<1, N>> {
    sub::<N>(__lhs.time_since_epoch(), __rhs.time_since_epoch())
}
