//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__random/mersenne_twister_engine.h, third_party/libc++/src/include/__random/random_device.h, third_party/libc++/src/include/__random/seed_seq.h, third_party/libc++/src/include/__random/uniform_int_distribution.h

use crate::lib::bit::__countl_zero;
use crate::lib::memory::allocator;
use crate::lib::string::basic_string;
use crate::lib::type_traits::integral_constant;
use crate::lib::vector::VectorU32Allocator;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream;
#[cfg(feature = "benchmarks")]
use crate::imports::{construct_with_token, destroy_45};
#[cfg(feature = "unittests")]
use crate::lib::absl::random::bit_gen_ref::BitGenRef;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct mersenne_twister_engine<
    const W: usize,
    const N: usize,
    const M: usize,
    const A: usize,
    const U: usize,
    const D: usize,
    const S: usize,
    const B: usize,
    const T: usize,
    const C: usize,
    const L: usize,
    const F: usize,
> {
    pub __x: [usize; N],
    pub __i: usize,
}

pub type MersenneTwisterEngine32 =
    mersenne_twister_engine<32, 624, 397, 2567483615, 11, 0xffffffff, 7, 2636928640, 15, 4022730752, 18, 1812433253>;

pub type MersenneTwisterEngine64 = mersenne_twister_engine<
    64,
    312,
    156,
    13043109905998158313,
    29,
    6148914691236517205,
    17,
    8202884508482404352,
    37,
    18444473444759240704,
    43,
    6364136223846793005,
>;

impl<
    const W: usize,
    const N: usize,
    const M: usize,
    const A: usize,
    const U: usize,
    const D: usize,
    const S: usize,
    const B: usize,
    const T: usize,
    const C: usize,
    const L: usize,
    const F: usize,
> mersenne_twister_engine<W, N, M, A, U, D, S, B, T, C, L, F>
{
    #[inline]
    pub unsafe fn construct(this: *mut Self, __sd: usize)
    where
        Self: Seed,
    {
        <Self as Seed>::seed(this, __sd);
    }

    #[inline]
    pub unsafe fn __update_state_with_k(this: *mut Self, __i: usize, __k: usize) {
        let j = __i.wrapping_add(1) % N;
        let mask: usize = (1 << 31) - 1;
        let yp = (*(&raw mut (*this).__x as *mut usize).add(__i) & !mask)
            | (*(&raw mut (*this).__x as *mut usize).add(j) & mask);
        *(&raw mut (*this).__x as *mut usize).add(__i) =
            *(&raw mut (*this).__x as *mut usize).add(__k) ^ Self::__rshift::<1>(yp) ^ (A * (yp & 1));
    }

    #[inline]
    pub unsafe fn __update_state(this: *mut Self, __i: usize) {
        Self::__update_state_with_k(this, __i, __i.wrapping_add(M) % N);
    }

    #[inline]
    pub unsafe fn __update_all_states(this: *mut Self) {
        let mut i: usize = 0;
        // This is split into two loops to help the compiler vectorize the code
        while i != N - M {
            Self::__update_state(this, i);
            i = i.wrapping_add(1);
        }
        let mut j: usize = 0;
        while i != N {
            Self::__update_state_with_k(this, i, j);
            i = i.wrapping_add(1);
            j = j.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn __rshift<const K: i32>(__x: usize) -> usize { __x >> K }
}

impl MersenneTwisterEngine32 {
    #[inline]
    pub unsafe fn __lshift<const N: i32>(__x: usize) -> usize { (__x << N) & 0xffffffff }
}

impl MersenneTwisterEngine64 {
    #[inline]
    pub unsafe fn __lshift<const N: i32>(__x: usize) -> usize { (__x << N) & usize::MAX }
}

pub trait Seed: Sized {
    unsafe fn seed(this: *mut Self, __sd: usize);
}

#[cfg(feature = "testing")]
impl Seed for MersenneTwisterEngine32 {
    #[inline(always)]
    unsafe fn seed(this: *mut Self, __sd: usize) { MersenneTwisterEngine32::seed(this, __sd) }
}

#[cfg(feature = "redline")]
impl Seed for MersenneTwisterEngine64 {
    #[inline(always)]
    unsafe fn seed(this: *mut Self, __sd: usize) { MersenneTwisterEngine64::seed(this, __sd) }
}

#[cfg(feature = "testing")]
impl fuzzing_mock_stream::Call for MersenneTwisterEngine32 {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> usize { MersenneTwisterEngine32::call(this) }
}

#[cfg(feature = "redline")]
impl fuzzing_mock_stream::Call for MersenneTwisterEngine64 {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> usize { MersenneTwisterEngine64::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct random_device {
    pub __f: i32,
}

impl random_device {
    // constructors

    #[cfg(feature = "benchmarks")]
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"/dev/urandom".as_ptr(), rt::zeroed!(allocator<i8>));
            construct_with_token(this, t.live());
        }
    }
}

#[cfg(feature = "benchmarks")]
impl rt::Destroy for random_device {
    #[inline(always)]
    unsafe fn destroy(this: *mut random_device) { destroy_45(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct seed_seq {
    pub __v: VectorU32Allocator,
}

impl seed_seq {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorU32Allocator::destroy(&raw mut (*this).__v); }

    #[inline]
    pub unsafe fn _tp(__x: u32) -> u32 { __x ^ (__x >> 27) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __independent_bits_engine<_Engine, _UIntType, T = _UIntType> {
    pub __e: *mut _Engine,
    pub __w: usize,
    pub __w0: usize,
    pub __n: usize,
    pub __n0: usize,
    pub __y0: usize,
    pub __y1: usize,
    pub __mask0: T,
    pub __mask1: T,
    pub _of: std::marker::PhantomData<_UIntType>,
}

pub type IndependentBitsEngineMt19937 = __independent_bits_engine<MersenneTwisterEngine32, u32, usize>;

pub type IndependentBitsEngineRandomNumberGenerator = __independent_bits_engine<RandomNumberGenerator, usize, u32>;

impl<_Engine: Copy, _UIntType: Copy, T: Copy> __independent_bits_engine<_Engine, _UIntType, T> {
    /// generating functions
    #[inline]
    pub unsafe fn call(this: *mut Self) -> _UIntType
    where
        Self: Eval<_UIntType>,
    {
        <Self as Eval<_UIntType>>::__eval(this, rt::zeroed!(integral_constant<bool>))
    }
}

pub trait Call<_UIntType>: Sized {
    unsafe fn call(this: *mut Self) -> _UIntType;
}

#[cfg(feature = "unittests")]
impl Call<usize> for __independent_bits_engine<BitGenRef, usize> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> usize { <__independent_bits_engine<BitGenRef, usize>>::call(this) }
}

#[cfg(feature = "unittests")]
impl Call<u32> for IndependentBitsEngineMt19937 {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> u32 { IndependentBitsEngineMt19937::call(this) }
}

#[cfg(feature = "redline")]
impl Call<usize> for __independent_bits_engine<MersenneTwisterEngine64, usize> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> usize { <__independent_bits_engine<MersenneTwisterEngine64, usize>>::call(this) }
}

#[cfg(feature = "unittests")]
impl Call<usize> for IndependentBitsEngineRandomNumberGenerator {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> usize { IndependentBitsEngineRandomNumberGenerator::call(this) }
}

#[cfg(feature = "testing")]
impl Call<usize> for __independent_bits_engine<MersenneTwisterEngine32, usize> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> usize {
        <__independent_bits_engine<MersenneTwisterEngine32, usize>>::call_mt19937(this)
    }
}

impl<_Engine: Copy> __independent_bits_engine<_Engine, usize> {
    /// constructors and seeding functions
    pub unsafe fn construct_ref(this: *mut Self, __e: *mut _Engine, __w: usize) {
        (*this).__e = __e;
        (*this).__w = __w;
        (*this).__n = (*this).__w / 64 + ((*this).__w % 64 != 0) as usize;
        (*this).__w0 = rt::div((*this).__w, (*this).__n);
        (*this).__y0 = 0;
        if 0usize.wrapping_sub((*this).__y0) > rt::div((*this).__y0, (*this).__n) {
            (*this).__n = (*this).__n.wrapping_add(1);
            (*this).__w0 = rt::div((*this).__w, (*this).__n);
            if (*this).__w0 < 64 {
                (*this).__y0 = 0usize.wrapping_shr((*this).__w0 as u32).wrapping_shl((*this).__w0 as u32);
            } else {
                (*this).__y0 = 0;
            }
        }
        (*this).__n0 = (*this).__n.wrapping_sub(rt::rem((*this).__w, (*this).__n));
        if (*this).__w0 < 64 - 1 {
            (*this).__y1 = 0usize
                .wrapping_shr((*this).__w0.wrapping_add(1) as u32)
                .wrapping_shl((*this).__w0.wrapping_add(1) as u32);
        } else {
            (*this).__y1 = 0;
        }
        (*this).__mask0 =
            if (*this).__w0 > 0 { (!0i32 as usize).wrapping_shr(64usize.wrapping_sub((*this).__w0) as u32) } else { 0 };
        (*this).__mask1 = if (*this).__w0 < 64 - 1 {
            (!0i32 as usize).wrapping_shr(64usize.wrapping_sub((*this).__w0.wrapping_add(1)) as u32)
        } else {
            !0i32 as usize
        };
    }

    #[inline]
    pub unsafe fn __eval(this: *mut Self, p1: integral_constant<bool>) -> usize
    where
        _Engine: fuzzing_mock_stream::Call,
    {
        <_Engine as fuzzing_mock_stream::Call>::call((*this).__e) & (*this).__mask0
    }
}

pub trait Construct<_Engine>: Sized {
    unsafe fn construct(this: *mut Self, __e: *mut _Engine, __w: usize);
}

impl<_UIntType: Copy> __independent_bits_engine<MersenneTwisterEngine32, _UIntType, usize> {
    pub unsafe fn construct(this: *mut Self, __e: *mut MersenneTwisterEngine32, __w: usize) {
        (*this).__e = __e;
        (*this).__w = __w;
        (*this).__n = (*this).__w / 32 + ((*this).__w % 32 != 0) as usize;
        (*this).__w0 = rt::div((*this).__w, (*this).__n);
        if (*this).__w0 < 64 {
            (*this).__y0 = 4294967296usize.wrapping_shr((*this).__w0 as u32).wrapping_shl((*this).__w0 as u32);
        } else {
            (*this).__y0 = 0;
        }
        if 4294967296usize.wrapping_sub((*this).__y0) > rt::div((*this).__y0, (*this).__n) {
            (*this).__n = (*this).__n.wrapping_add(1);
            (*this).__w0 = rt::div((*this).__w, (*this).__n);
            if (*this).__w0 < 64 {
                (*this).__y0 = 4294967296usize.wrapping_shr((*this).__w0 as u32).wrapping_shl((*this).__w0 as u32);
            } else {
                (*this).__y0 = 0;
            }
        }
        (*this).__n0 = (*this).__n.wrapping_sub(rt::rem((*this).__w, (*this).__n));
        if (*this).__w0 < 64 - 1 {
            (*this).__y1 = 4294967296usize
                .wrapping_shr((*this).__w0.wrapping_add(1) as u32)
                .wrapping_shl((*this).__w0.wrapping_add(1) as u32);
        } else {
            (*this).__y1 = 0;
        }
        (*this).__mask0 =
            if (*this).__w0 > 0 { (!0i32 as usize).wrapping_shr(64usize.wrapping_sub((*this).__w0) as u32) } else { 0 };
        (*this).__mask1 = if (*this).__w0 < 64 - 1 {
            (!0i32 as usize).wrapping_shr(64usize.wrapping_sub((*this).__w0.wrapping_add(1)) as u32)
        } else {
            !0i32 as usize
        };
    }
}

#[cfg(feature = "unittests")]
impl Construct<BitGenRef> for __independent_bits_engine<BitGenRef, usize> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __e: *mut BitGenRef, __w: usize) {
        <__independent_bits_engine<BitGenRef, usize>>::construct_ref(this, __e, __w)
    }
}

impl Construct<MersenneTwisterEngine64> for __independent_bits_engine<MersenneTwisterEngine64, usize> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __e: *mut MersenneTwisterEngine64, __w: usize) {
        <__independent_bits_engine<MersenneTwisterEngine64, usize>>::construct_ref(this, __e, __w)
    }
}

impl<_UIntType: Copy> Construct<MersenneTwisterEngine32>
    for __independent_bits_engine<MersenneTwisterEngine32, _UIntType, usize>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __e: *mut MersenneTwisterEngine32, __w: usize) {
        __independent_bits_engine::<MersenneTwisterEngine32, _UIntType, usize>::construct(this, __e, __w)
    }
}

#[cfg(feature = "unittests")]
impl Construct<RandomNumberGenerator> for IndependentBitsEngineRandomNumberGenerator {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __e: *mut RandomNumberGenerator, __w: usize) {
        IndependentBitsEngineRandomNumberGenerator::construct_random_number_generator(this, __e, __w)
    }
}

pub trait Eval<_UIntType>: Sized {
    unsafe fn __eval(this: *mut Self, p1: integral_constant<bool>) -> _UIntType;
}

impl<_Engine: Copy> Eval<usize> for __independent_bits_engine<_Engine, usize>
where
    _Engine: fuzzing_mock_stream::Call,
{
    #[inline(always)]
    unsafe fn __eval(this: *mut Self, p1: integral_constant<bool>) -> usize {
        <__independent_bits_engine<_Engine, usize>>::__eval(this, p1)
    }
}

#[cfg(feature = "unittests")]
impl Eval<u32> for IndependentBitsEngineMt19937 {
    #[inline(always)]
    unsafe fn __eval(this: *mut Self, p1: integral_constant<bool>) -> u32 {
        IndependentBitsEngineMt19937::__eval_true_type(this, p1)
    }
}

#[cfg(feature = "unittests")]
impl Eval<usize> for IndependentBitsEngineRandomNumberGenerator {
    #[inline(always)]
    unsafe fn __eval(this: *mut Self, p1: integral_constant<bool>) -> usize {
        IndependentBitsEngineRandomNumberGenerator::__eval_true_type(this, p1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution<_IntType> {
    pub __p: uniform_int_distribution_param_type<_IntType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_param_type<_IntType> {
    pub __a: _IntType,
    pub __b: _IntType,
}

impl<_IntType: Copy> uniform_int_distribution_param_type<_IntType> {
    #[inline]
    pub unsafe fn new(__a: _IntType, __b: _IntType) -> Self { Self { __a, __b } }

    #[inline]
    pub unsafe fn a(self) -> _IntType { self.__a }

    #[inline]
    pub unsafe fn b(self) -> _IntType { self.__b }
}

impl uniform_int_distribution<isize> {
    // constructors and reset functions

    #[inline]
    pub unsafe fn new() -> Self { Self::with_a(0, isize::MAX) }
}

impl<_IntType: Copy> uniform_int_distribution<_IntType> {
    #[inline]
    pub unsafe fn with_a(__a: _IntType, __b: _IntType) -> Self {
        Self { __p: uniform_int_distribution_param_type::<_IntType>::new(__a, __b) }
    }
}

impl uniform_int_distribution<isize> {
    pub unsafe fn call_g<_URNG: Copy, T: Copy>(
        this: *mut Self,
        __g: *mut _URNG,
        __p: *const uniform_int_distribution_param_type<isize>,
    ) -> isize
    where
        __independent_bits_engine<_URNG, usize, T>: Construct<_URNG> + Call<usize>,
    {
        let rp = ((*__p).b() as usize).wrapping_sub((*__p).a() as usize).wrapping_add(1);
        if rp == 1 {
            return (*__p).a();
        }
        let dt: usize = 64;
        if rp == 0 {
            return {
                rt::local!(__independent_bits_engine<_URNG, usize, T>, t = <__independent_bits_engine<_URNG, usize, T> as Construct<_URNG>>::construct(__g, dt));
                <__independent_bits_engine<_URNG, usize, T> as Call<usize>>::call(t) as isize
            };
        }
        let mut w = dt.wrapping_sub(__countl_zero(rp) as usize).wrapping_sub(1);
        if (rp & usize::MAX.wrapping_shr(dt.wrapping_sub(w) as u32)) != 0 {
            w = w.wrapping_add(1);
        }
        rt::local!(__independent_bits_engine<_URNG, usize, T>, e = <__independent_bits_engine<_URNG, usize, T> as Construct<_URNG>>::construct(__g, w));
        let mut u: usize = 0;
        loop {
            u = <__independent_bits_engine<_URNG, usize, T> as Call<usize>>::call(e);
            if u < rp {
                break;
            }
        }
        (u as isize).wrapping_add((*__p).a())
    }
}
