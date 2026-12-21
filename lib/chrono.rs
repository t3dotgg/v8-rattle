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

use std::marker::PhantomData;
use crate::lib::compare::{partial_ordering, strong_ordering};
use crate::lib::ratio::{kilo, mega, micro, milli, nano, ratio};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DurationCastRatio_2<_FromDuration, _ToDuration> {
    pub _empty: u8,
    pub _of: PhantomData<(_FromDuration, _ToDuration)>,
}

impl<const N: isize> DurationCastRatio_2<duration<i64, ratio<1, N>>, duration<rt::f80, ratio<1, N>>> {
    #[inline]
    pub unsafe fn call(self, __fd: duration<i64, ratio<1, N>>) -> duration<rt::f80, ratio<1, N>> {
        duration::from_rtf80(Ptr::to(&mut rt::f80_from_i64(__fd.count())))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DurationCastRatio<_FromDuration, _ToDuration, _Period = ratio<1, 1000000000>> {
    pub _empty: u8,
    pub _of: PhantomData<(_FromDuration, _ToDuration, _Period)>,
}

pub type DurationCastNano = DurationCastRatio<nanoseconds, duration<f64, ratio<1>>>;

impl<const N: isize, const M: isize> DurationCastRatio<duration<i64, ratio<1, N>>, milliseconds, ratio<1, M>> {
    #[inline]
    pub unsafe fn call<const K: i64>(self, __fd: duration<i64, ratio<1, N>>) -> milliseconds {
        milliseconds::new(__fd.count() / K)
    }
}

#[cfg(feature = "benchmarks")]
rt::forward!(DurationCastNano as CallNanoseconds<1000000000, f64, 1, 0>: call(self, __fd: nanoseconds) -> duration<f64, ratio<1>> = Self::call);

impl<const N: isize, const M: isize, const K: i64> CallNanoseconds<N, i64, 1000, K>
    for DurationCastRatio<duration<i64, ratio<1, N>>, milliseconds, ratio<1, M>>
{
    #[inline(always)]
    unsafe fn call(&self, __fd: duration<i64, ratio<1, N>>) -> milliseconds {
        DurationCastRatio::<duration<i64, ratio<1, N>>, milliseconds, ratio<1, M>>::call::<K>(*self, __fd)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __duration_cast<_FromDuration, _ToDuration, _Period> {
    pub _empty: u8,
    pub _of: PhantomData<(_FromDuration, _ToDuration, _Period)>,
}

pub type DurationCastMega = __duration_cast<duration<rt::f80, ratio<1>>, duration<rt::f80, micro>, mega>;

pub type DurationCastKilo = __duration_cast<duration<rt::f80, ratio<1>>, duration<rt::f80, milli>, kilo>;

impl<const N: isize> __duration_cast<duration<rt::f80, ratio<1>>, duration<rt::f80, ratio<1, N>>, ratio<N>> {
    #[inline]
    pub unsafe fn call<const M: i64>(self, __fd: duration<rt::f80, ratio<1>>) -> duration<rt::f80, ratio<1, N>> {
        duration::from_rtf80(Ptr::to(&mut rt::f80_mul(__fd.count(), rt::f80_from_i64(M))))
    }
}

impl<const N: isize, const M: isize> __duration_cast<duration<i64, ratio<1, N>>, nanoseconds, ratio<M>> {
    #[inline]
    pub unsafe fn call<const K: i64>(self, __fd: duration<i64, ratio<1, N>>) -> nanoseconds {
        nanoseconds::new(__fd.count().wrapping_mul(K))
    }
}

impl<const N: isize, const M: i64> Call<rt::f80, 1, N, M>
    for __duration_cast<duration<rt::f80, ratio<1>>, duration<rt::f80, ratio<1, N>>, ratio<N>>
{
    #[inline(always)]
    unsafe fn call(&self, __fd: duration<rt::f80, ratio<1>>) -> duration<rt::f80, ratio<1, N>> {
        __duration_cast::<duration<rt::f80, ratio<1>>, duration<rt::f80, ratio<1, N>>, ratio<N>>::call::<M>(*self, __fd)
    }
}

impl<const N: isize, const M: isize, const K: i64> Call<i64, N, 1000000000, K>
    for __duration_cast<duration<i64, ratio<1, N>>, nanoseconds, ratio<M>>
{
    #[inline(always)]
    unsafe fn call(&self, __fd: duration<i64, ratio<1, N>>) -> nanoseconds {
        __duration_cast::<duration<i64, ratio<1, N>>, nanoseconds, ratio<M>>::call::<K>(*self, __fd)
    }
}

pub trait CallNanoseconds<const N: isize, T, const M: isize, const K: i64>: Sized {
    unsafe fn call(&self, __fd: duration<i64, ratio<1, N>>) -> duration<T, ratio<1, M>>;
}

pub trait Call<T, const N: isize, const M: isize, const K: i64>: Sized {
    unsafe fn call(&self, __fd: duration<T, ratio<1, N>>) -> duration<T, ratio<1, M>>;
}

#[inline]
pub unsafe fn duration_cast<const N: isize, T: Copy, const M: isize, const K: isize, const L: i64>(
    __fd: duration<i64, ratio<1, N>>,
) -> duration<T, ratio<1, M>>
where
    DurationCastRatio<duration<i64, ratio<1, N>>, duration<T, ratio<1, M>>, ratio<1, K>>: CallNanoseconds<N, T, M, L>,
{
    <DurationCastRatio<duration<i64, ratio<1, N>>, duration<T, ratio<1, M>>, ratio<1, K>> as CallNanoseconds<
        N,
        T,
        M,
        L,
    >>::call(
        &rt::zeroed::<DurationCastRatio<duration<i64, ratio<1, N>>, duration<T, ratio<1, M>>, ratio<1, K>>>(),
        __fd,
    )
}

#[inline]
pub unsafe fn duration_cast_duration<_Rep: Copy, const N: isize, const M: isize, const K: isize, const L: i64>(
    __fd: duration<_Rep, ratio<1, N>>,
) -> duration<_Rep, ratio<1, M>>
where
    __duration_cast<duration<_Rep, ratio<1, N>>, duration<_Rep, ratio<1, M>>, ratio<K>>: Call<_Rep, N, M, L>,
{
    <__duration_cast<duration<_Rep, ratio<1, N>>, duration<_Rep, ratio<1, M>>, ratio<K>> as Call<_Rep, N, M, L>>::call(
        &rt::zeroed::<__duration_cast<duration<_Rep, ratio<1, N>>, duration<_Rep, ratio<1, M>>, ratio<K>>>(),
        __fd,
    )
}

#[inline]
pub unsafe fn duration_cast_rtf80<const N: isize>(__fd: duration<i64, ratio<1, N>>) -> duration<rt::f80, ratio<1, N>> {
    rt::zeroed::<DurationCastRatio_2<duration<i64, ratio<1, N>>, duration<rt::f80, ratio<1, N>>>>().call(__fd)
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
    pub _of: PhantomData<_Period>,
}

pub type nanoseconds = duration<i64, nano>;

pub type microseconds = duration<i64, micro>;

pub type milliseconds = duration<i64, milli>;

pub type seconds = duration<i64, ratio<1>>;

impl<_Rep: Copy, const N: isize> duration<_Rep, ratio<1, N>> {
    #[inline]
    pub unsafe fn new(__r: _Rep) -> Self { Self { __rep: __r, _of: PhantomData } }

    /// conversions
    #[inline]
    pub unsafe fn from_0<const M: isize, const K: isize, const L: i64>(__d: duration<_Rep, ratio<1, M>>) -> Self
    where
        __duration_cast<duration<_Rep, ratio<1, M>>, Self, ratio<K>>: Call<_Rep, M, N, L>,
    {
        Self { __rep: duration_cast_duration::<_Rep, M, N, K, L>(__d).count(), _of: PhantomData }
    }

    // observer

    #[inline]
    pub unsafe fn count(self) -> _Rep { self.__rep }
}

impl<const N: isize> duration<rt::f80, ratio<1, N>> {
    #[inline]
    pub unsafe fn from_rtf80(__r: Ptr<rt::f80>) -> Self { Self { __rep: *__r, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_0_ratio(__d: duration<i64, ratio<1, N>>) -> Self {
        Self { __rep: duration_cast_rtf80(__d).count(), _of: PhantomData }
    }
}

impl<const N: isize> duration<i64, ratio<1, N>> {
    #[inline]
    pub unsafe fn from_i32(__r: i32) -> Self { Self { __rep: __r as i64, _of: PhantomData } }

    // special values

    #[inline]
    pub unsafe fn zero() -> Self { Self::new(duration_values::zero()) }
}

impl nanoseconds {
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().__rep = self.__rep.wrapping_add(1);
        self.p()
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
    __lhs: nanoseconds,
    __rhs: duration<i64, ratio<1, N>>,
) -> strong_ordering {
    let l = __lhs.count();
    let r = nanoseconds::from_0::<_, M, K>(__rhs).count();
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
    __rhs: duration<rt::f80, ratio<1>>,
) -> partial_ordering {
    let l = duration::from_0_ratio(__lhs).count();
    let r = duration::<rt::f80, ratio<1, N>>::from_0::<_, N, M>(__rhs).count();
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
    duration::new(__lhs.count().wrapping_sub(__rhs.count()))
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
    pub _of: PhantomData<_Clock>,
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
    sub(__lhs.time_since_epoch(), __rhs.time_since_epoch())
}
