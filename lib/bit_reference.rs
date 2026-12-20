// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit_reference

use crate::lib::algorithm::{__fill_n, __in_out_result};
use crate::opaque::{__iterator_pair, __single_iterator};
#[cfg(feature = "unittests")]
use crate::opaque::IteratorPairBool;
#[cfg(feature = "v8")]
use crate::lib::bitset::{Bitset1, __bitset};
#[cfg(feature = "v8")]
use crate::src::copies::lib::bit_reference::__fill_masked_range;
#[cfg(feature = "v8")]
use crate::src::copies::lib::vector::VectorBoolAllocator;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bit_reference<_Cp> {
    pub __seg: *mut usize,
    pub __mask: usize,
    pub _of: std::marker::PhantomData<_Cp>,
}

#[cfg(feature = "v8")]
pub type BitReference18 = __bit_reference<__bitset<18, 1146>>;

#[cfg(feature = "v8")]
pub type BitReference2 = __bit_reference<__bitset<2, 128>>;

#[cfg(feature = "unittests")]
pub type BitReference256 = __bit_reference<__bitset<256, 16383>>;

impl<_Cp: Copy> __bit_reference<_Cp> {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { (*self.__seg & self.__mask) != 0 }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __x: bool) -> *mut Self {
        if __x {
            *(*this).__seg |= (*this).__mask;
        } else {
            *(*this).__seg &= !(*this).__mask;
        }
        this
    }

    #[inline]
    pub unsafe fn new(__s: *mut usize, __m: usize) -> Self {
        Self { __seg: __s, __mask: __m, _of: std::marker::PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bit_const_reference<_Cp> {
    pub __seg: *const usize,
    pub __mask: usize,
    pub _of: std::marker::PhantomData<_Cp>,
}

#[cfg(feature = "v8")]
pub type BitConstReference18 = __bit_const_reference<__bitset<18, 1146>>;

#[cfg(feature = "unittests")]
pub type BitConstReference256 = __bit_const_reference<__bitset<256, 16383>>;

impl<_Cp: Copy> __bit_const_reference<_Cp> {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { (*self.__seg & self.__mask) != 0 }

    #[inline]
    pub unsafe fn new(__s: *const usize, __m: usize) -> Self {
        Self { __seg: __s, __mask: __m, _of: std::marker::PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bit_iterator<_Cp, const IS_CONST: bool, T = *const usize> {
    pub __seg: T,
    pub __ctz: u32,
    pub _of: std::marker::PhantomData<_Cp>,
}

#[cfg(feature = "v8")]
pub type BitIterator1 = __bit_iterator<Bitset1<8>, true>;

#[cfg(feature = "v8")]
pub type BitIterator2NoIsConst = __bit_iterator<__bitset<2, 128>, false, *mut usize>;

#[cfg(feature = "v8")]
pub type BitIterator2IsConst = __bit_iterator<__bitset<2, 128>, true>;

#[cfg(feature = "v8")]
pub type BitIteratorBool = __bit_iterator<VectorBoolAllocator, false, *mut usize>;

impl<_Cp: Copy> __bit_iterator<_Cp, false, *mut usize> {
    #[inline]
    pub unsafe fn add_assign(this: *mut Self, mut __n: isize) -> *mut Self {
        if __n >= 0 {
            (*this).__seg = (*this).__seg.offset(__n.wrapping_add((*this).__ctz as isize) / 64);
        } else {
            (*this).__seg =
                (*this).__seg.offset(__n.wrapping_sub(64).wrapping_add((*this).__ctz as isize).wrapping_add(1) / 64);
        }
        __n &= (64u32 - 1) as isize;
        (*this).__ctz = (__n.wrapping_add((*this).__ctz as isize) % 64) as u32;
        this
    }
}

impl<_Cp: Copy> __bit_iterator<_Cp, true> {
    #[inline]
    pub unsafe fn add_assign_2(this: *mut Self, mut __n: isize) -> *mut Self {
        if __n >= 0 {
            (*this).__seg = (*this).__seg.offset(__n.wrapping_add((*this).__ctz as isize) / 64);
        } else {
            (*this).__seg =
                (*this).__seg.offset(__n.wrapping_sub(64).wrapping_add((*this).__ctz as isize).wrapping_add(1) / 64);
        }
        __n &= (64u32 - 1) as isize;
        (*this).__ctz = (__n.wrapping_add((*this).__ctz as isize) % 64) as u32;
        this
    }
}

impl<_Cp: Copy, const IS_CONST: bool, T: Copy> __bit_iterator<_Cp, IS_CONST, T> {
    #[inline]
    pub unsafe fn add(self, __n: isize) -> Self
    where
        Self: AddAssign,
    {
        let mut t = self;
        <Self as AddAssign>::add_assign(&raw mut t, __n);
        t
    }

    #[inline]
    pub unsafe fn new(__s: T, __ctz: u32) -> Self { Self { __seg: __s, __ctz, _of: std::marker::PhantomData } }
}

#[inline]
pub unsafe fn sub<_Cp: Copy>(__x: __bit_iterator<_Cp, true>, __y: __bit_iterator<_Cp, true>) -> isize {
    rt::ptr_diff(__x.__seg, __y.__seg)
        .wrapping_mul(64)
        .wrapping_add(__x.__ctz as isize)
        .wrapping_sub(__y.__ctz as isize)
}

#[inline]
pub unsafe fn eq<_Cp: Copy>(__x: __bit_iterator<_Cp, true>, __y: __bit_iterator<_Cp, true>) -> bool {
    __x.__seg == __y.__seg && __x.__ctz == __y.__ctz
}

pub trait AddAssign: Sized {
    unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self;
}

impl<_Cp: Copy> AddAssign for __bit_iterator<_Cp, false, *mut usize> {
    #[inline(always)]
    unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self {
        __bit_iterator::<_Cp, false, *mut usize>::add_assign(this, __n)
    }
}

impl<_Cp: Copy> AddAssign for __bit_iterator<_Cp, true> {
    #[inline(always)]
    unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self {
        <__bit_iterator<_Cp, true>>::add_assign_2(this, __n)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecializedAlgorithmBitIteratorSingleIterator<_Ranges0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Ranges0>,
}

impl<T: Copy> SpecializedAlgorithmBitIteratorSingleIterator<__single_iterator<__bit_iterator<T, false, *mut usize>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __impl(mut __first: __bit_iterator<T, false, *mut usize>, mut __n: usize) {
        let bits_per_word: i32 = 64;
        // do first partial word
        if __first.__ctz != 0 {
            let clz_f = (bits_per_word as u32).wrapping_sub(__first.__ctz) as usize;
            let dn = clz_f.min(__n);
            __fill_masked_range(__first.__seg, clz_f.wrapping_sub(dn) as u32, __first.__ctz, false);
            __n = __n.wrapping_sub(dn);
            __first.__seg = __first.__seg.add(1);
        }
        // do middle whole words
        let nw = __n / bits_per_word as usize;
        __fill_n::<usize>(__first.__seg, nw, &0);
        __n = __n.wrapping_sub(nw * bits_per_word as usize);
        // do last partial word
        if __n > 0 {
            __first.__seg = __first.__seg.add(nw);
            __fill_masked_range(__first.__seg, (bits_per_word as usize).wrapping_sub(__n) as u32, 0, false);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __impl_fill_val(mut __first: __bit_iterator<T, false, *mut usize>, mut __n: usize) {
        let bits_per_word: i32 = 64;
        // do first partial word
        if __first.__ctz != 0 {
            let clz_f = (bits_per_word as u32).wrapping_sub(__first.__ctz) as usize;
            let dn = clz_f.min(__n);
            __fill_masked_range(__first.__seg, clz_f.wrapping_sub(dn) as u32, __first.__ctz, true);
            __n = __n.wrapping_sub(dn);
            __first.__seg = __first.__seg.add(1);
        }
        // do middle whole words
        let nw = __n / bits_per_word as usize;
        __fill_n::<usize>(__first.__seg, nw, &usize::MAX);
        __n = __n.wrapping_sub(nw * bits_per_word as usize);
        // do last partial word
        if __n > 0 {
            __first.__seg = __first.__seg.add(nw);
            __fill_masked_range(__first.__seg, (bits_per_word as usize).wrapping_sub(__n) as u32, 0, true);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call(
        __first: __bit_iterator<T, false, *mut usize>,
        __n: usize,
        __value: *const bool,
    ) -> __bit_iterator<T, false, *mut usize> {
        if __n <= 0 {
            return __first;
        }
        if *__value {
            Self::__impl_fill_val(__first, __n);
        } else {
            Self::__impl(__first, __n);
        }
        __first.add(__n as isize)
    }
}

pub trait Call_2<T, _Size, _Tp>: Sized {
    unsafe fn call(
        __first: __bit_iterator<T, false, *mut usize>,
        __n: _Size,
        __value: *const _Tp,
    ) -> __bit_iterator<T, false, *mut usize>;
}

#[cfg(feature = "v8")]
impl<T: Copy> Call_2<T, usize, bool>
    for SpecializedAlgorithmBitIteratorSingleIterator<__single_iterator<__bit_iterator<T, false, *mut usize>>>
{
    #[inline(always)]
    unsafe fn call(
        __first: __bit_iterator<T, false, *mut usize>,
        __n: usize,
        __value: *const bool,
    ) -> __bit_iterator<T, false, *mut usize> {
        SpecializedAlgorithmBitIteratorSingleIterator::<__single_iterator<__bit_iterator<T, false, *mut usize>>>::call(
            __first, __n, __value,
        )
    }
}

#[cfg(feature = "unittests")]
impl Call_2<VectorBoolAllocator, u32, i32>
    for SpecializedAlgorithmBitIteratorSingleIterator<__single_iterator<BitIteratorBool>>
{
    #[inline(always)]
    unsafe fn call(__first: BitIteratorBool, __n: u32, __value: *const i32) -> BitIteratorBool {
        SpecializedAlgorithmBitIteratorSingleIterator::<__single_iterator<BitIteratorBool>>::call_u32(
            __first, __n, __value,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __specialized_algorithm<_Ranges0, _Ranges1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Ranges0, _Ranges1)>,
}

#[cfg(feature = "v8")]
pub type SpecializedAlgorithmBitset =
    __specialized_algorithm<__iterator_pair<BitIterator2NoIsConst>, __single_iterator<BitIterator2NoIsConst>>;

#[cfg(feature = "unittests")]
pub type SpecializedAlgorithmBool = __specialized_algorithm<IteratorPairBool, __single_iterator<BitIteratorBool>>;

impl<T: Copy, const N: bool, U: Copy>
    __specialized_algorithm<
        __iterator_pair<__bit_iterator<T, N, U>>,
        __single_iterator<__bit_iterator<T, false, *mut usize>>,
    >
{
    #[inline]
    pub unsafe fn call(
        __first: __bit_iterator<T, N, U>,
        __last: __bit_iterator<T, N, U>,
        __result: __bit_iterator<T, false, *mut usize>,
    ) -> __in_out_result<__bit_iterator<T, N, U>, __bit_iterator<T, false, *mut usize>>
    where
        Self: AlignedImpl<T, N, U> + UnalignedImpl<T, N, U>,
    {
        if __first.__ctz == __result.__ctz {
            return __in_out_result::<__bit_iterator<T, N, U>, __bit_iterator<T, false, *mut usize>> {
                __in: __last,
                __out: <Self as AlignedImpl<T, N, U>>::__aligned_impl(__first, __last, __result),
            };
        }
        __in_out_result::<__bit_iterator<T, N, U>, __bit_iterator<T, false, *mut usize>> {
            __in: __last,
            __out: <Self as UnalignedImpl<T, N, U>>::__unaligned_impl(__first, __last, __result),
        }
    }
}

pub trait AlignedImpl<T, const N: bool, U>: Sized {
    unsafe fn __aligned_impl(
        __first: __bit_iterator<T, N, U>,
        __last: __bit_iterator<T, N, U>,
        __result: __bit_iterator<T, false, *mut usize>,
    ) -> __bit_iterator<T, false, *mut usize>;
}

#[cfg(feature = "v8")]
impl AlignedImpl<__bitset<2, 128>, false, *mut usize> for SpecializedAlgorithmBitset {
    #[inline(always)]
    unsafe fn __aligned_impl(
        __first: BitIterator2NoIsConst,
        __last: BitIterator2NoIsConst,
        __result: BitIterator2NoIsConst,
    ) -> BitIterator2NoIsConst {
        SpecializedAlgorithmBitset::__aligned_impl(__first, __last, __result)
    }
}

#[cfg(feature = "unittests")]
impl AlignedImpl<VectorBoolAllocator, true, *const usize> for SpecializedAlgorithmBool {
    #[inline(always)]
    unsafe fn __aligned_impl(
        __first: __bit_iterator<VectorBoolAllocator, true>,
        __last: __bit_iterator<VectorBoolAllocator, true>,
        __result: BitIteratorBool,
    ) -> BitIteratorBool {
        SpecializedAlgorithmBool::__aligned_impl(__first, __last, __result)
    }
}

pub trait UnalignedImpl<T, const N: bool, U>: Sized {
    unsafe fn __unaligned_impl(
        __first: __bit_iterator<T, N, U>,
        __last: __bit_iterator<T, N, U>,
        __result: __bit_iterator<T, false, *mut usize>,
    ) -> __bit_iterator<T, false, *mut usize>;
}

#[cfg(feature = "v8")]
impl UnalignedImpl<__bitset<2, 128>, false, *mut usize> for SpecializedAlgorithmBitset {
    #[inline(always)]
    unsafe fn __unaligned_impl(
        __first: BitIterator2NoIsConst,
        __last: BitIterator2NoIsConst,
        __result: BitIterator2NoIsConst,
    ) -> BitIterator2NoIsConst {
        SpecializedAlgorithmBitset::__unaligned_impl(__first, __last, __result)
    }
}

#[cfg(feature = "unittests")]
impl UnalignedImpl<VectorBoolAllocator, true, *const usize> for SpecializedAlgorithmBool {
    #[inline(always)]
    unsafe fn __unaligned_impl(
        __first: __bit_iterator<VectorBoolAllocator, true>,
        __last: __bit_iterator<VectorBoolAllocator, true>,
        __result: BitIteratorBool,
    ) -> BitIteratorBool {
        SpecializedAlgorithmBool::__unaligned_impl(__first, __last, __result)
    }
}

pub trait Call<T, U>: Sized {
    unsafe fn call(__first: T, __last: T, __result: U) -> __in_out_result<T, U>;
}

impl<T: Copy, const N: bool, U: Copy> Call<__bit_iterator<T, N, U>, __bit_iterator<T, false, *mut usize>>
    for __specialized_algorithm<
        __iterator_pair<__bit_iterator<T, N, U>>,
        __single_iterator<__bit_iterator<T, false, *mut usize>>,
    >
where
    Self: AlignedImpl<T, N, U> + UnalignedImpl<T, N, U>,
{
    #[inline(always)]
    unsafe fn call(
        __first: __bit_iterator<T, N, U>,
        __last: __bit_iterator<T, N, U>,
        __result: __bit_iterator<T, false, *mut usize>,
    ) -> __in_out_result<__bit_iterator<T, N, U>, __bit_iterator<T, false, *mut usize>> {
        __specialized_algorithm::<
            __iterator_pair<__bit_iterator<T, N, U>>,
            __single_iterator<__bit_iterator<T, false, *mut usize>>,
        >::call(__first, __last, __result)
    }
}
