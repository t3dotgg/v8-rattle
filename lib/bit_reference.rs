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

use std::marker::PhantomData;
use crate::imports::__libcpp_verbose_abort;
use crate::lib::algorithm::{CallWithFirstBitset, CallWithFirstBitsetWithN, __fill_n, __in_out_result, copy};
use crate::lib::bitset::__bitset;
use crate::opaque::{__iterator_pair, __single_iterator};
use crate::src::copies::lib::vector::VectorBool;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::ToBool;

// The `__x_mask` functions are designed to work exclusively with any unsigned `_StorageType`s, including small
// integral types such as unsigned char/short, `uint8_t`, and `uint16_t`. To prevent undefined behavior or
// ambiguities due to integral promotions for the small integral types, all intermediate bitwise operations are
// explicitly cast back to the unsigned `_StorageType`.

/// Creates a mask of type `_StorageType` with a specified number of leading zeros (__clz) and sets all remaining
/// bits to one.
#[inline]
pub unsafe fn __trailing_mask(__clz: u32) -> usize { (!0usize).wrapping_shr(__clz) }

/// Creates a mask of type `_StorageType` with a specified number of trailing zeros (__ctz) and sets all remaining
/// bits to one.
#[inline]
pub unsafe fn __leading_mask(__ctz: u32) -> usize { (!0usize).wrapping_shl(__ctz) }

/// Creates a mask of type `_StorageType` with a specified number of leading zeros (__clz), a specified number of
/// trailing zeros (__ctz), and sets all bits in between to one.
#[inline]
pub unsafe fn __middle_mask(__clz: u32, __ctz: u32) -> usize { __leading_mask(__ctz) & __trailing_mask(__clz) }

/// This function is designed to operate correctly even for smaller integral types like `uint8_t`, `uint16_t`,
/// or `unsigned short`.
/// See https://github.com/llvm/llvm-project/pull/122410.
#[inline]
pub unsafe fn __fill_masked_range(__word: *mut usize, __clz: u32, __ctz: u32, __fill_val: bool) {
    rt::check!((__ctz.wrapping_add(__clz) as usize) < size_of::<usize>() * 8, __libcpp_verbose_abort(c"%s".as_ptr(), c"__bit_reference:112: libc++ Hardening assertion __ctz + __clz < sizeof(_StorageType) * 8 failed: __fill_masked_range called with invalid range\n".as_ptr()));
    let m = __middle_mask(__clz, __ctz);
    if __fill_val {
        *__word |= m;
    } else {
        *__word &= !m;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bit_reference<_Cp> {
    pub __seg: *mut usize,
    pub __mask: usize,
    pub _of: PhantomData<_Cp>,
}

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
    pub unsafe fn new(__s: *mut usize, __m: usize) -> Self { Self { __seg: __s, __mask: __m, _of: PhantomData } }
}

impl<_Cp: Copy> ToBool for __bit_reference<_Cp> {
    #[inline(always)]
    unsafe fn to_bool(this: Self) -> bool { __bit_reference::<_Cp>::to_bool(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bit_const_reference<_Cp> {
    pub __seg: *const usize,
    pub __mask: usize,
    pub _of: PhantomData<_Cp>,
}

impl<_Cp: Copy> __bit_const_reference<_Cp> {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { (*self.__seg & self.__mask) != 0 }

    #[inline]
    pub unsafe fn new(__s: *const usize, __m: usize) -> Self { Self { __seg: __s, __mask: __m, _of: PhantomData } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bit_iterator<_Cp, const IS_CONST: bool, T = *const usize> {
    pub __seg: T,
    pub __ctz: u32,
    pub _of: PhantomData<_Cp>,
}

pub type BitIteratorBitset = __bit_iterator<__bitset<2, 128>, false, *mut usize>;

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
    pub unsafe fn new(__s: T, __ctz: u32) -> Self { Self { __seg: __s, __ctz, _of: PhantomData } }
}

#[inline]
pub unsafe fn sub<_Cp: Copy>(__x: __bit_iterator<_Cp, true>, __y: __bit_iterator<_Cp, true>) -> isize {
    rt::ptr_diff(__x.__seg, __y.__seg)
        .wrapping_mul(64)
        .wrapping_add(__x.__ctz as isize)
        .wrapping_sub(__y.__ctz as isize)
}

#[inline]
pub unsafe fn sub_bitset(__x: BitIteratorBitset, __y: BitIteratorBitset) -> isize {
    rt::ptr_diff(__x.__seg, __y.__seg)
        .wrapping_mul(64)
        .wrapping_add(__x.__ctz as isize)
        .wrapping_sub(__y.__ctz as isize)
}

#[inline]
pub unsafe fn eq<_Cp: Copy>(__x: __bit_iterator<_Cp, true>, __y: __bit_iterator<_Cp, true>) -> bool {
    __x.__seg == __y.__seg && __x.__ctz == __y.__ctz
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
        <__bit_iterator<_Cp, true>>::add_assign(this, __n)
    }
}

pub trait AddAssign: Sized {
    unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecializedAlgorithmBitIteratorSingleIterator<_Ranges0> {
    pub _empty: u8,
    pub _of: PhantomData<_Ranges0>,
}

pub type SpecializedAlgorithmFillN =
    SpecializedAlgorithmBitIteratorSingleIterator<__single_iterator<__bit_iterator<VectorBool, false, *mut usize>>>;

impl<T: Copy> SpecializedAlgorithmBitIteratorSingleIterator<__single_iterator<__bit_iterator<T, false, *mut usize>>> {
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
        __fill_n(__first.__seg, nw, &0);
        __n = __n.wrapping_sub(nw.wrapping_mul(bits_per_word as usize));
        // do last partial word
        if __n > 0 {
            __first.__seg = __first.__seg.add(nw);
            __fill_masked_range(__first.__seg, (bits_per_word as usize).wrapping_sub(__n) as u32, 0, false);
        }
    }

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
        __fill_n(__first.__seg, nw, &usize::MAX);
        __n = __n.wrapping_sub(nw.wrapping_mul(bits_per_word as usize));
        // do last partial word
        if __n > 0 {
            __first.__seg = __first.__seg.add(nw);
            __fill_masked_range(__first.__seg, (bits_per_word as usize).wrapping_sub(__n) as u32, 0, true);
        }
    }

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

impl<T: Copy> CallWithFirstBitsetWithN<T, usize, bool>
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
rt::forward!(SpecializedAlgorithmFillN as CallWithFirstBitsetWithN<VectorBool, u32, i32>: call(__first: __bit_iterator<VectorBool, false, *mut usize>, __n: u32, __value: *const i32) -> __bit_iterator<VectorBool, false, *mut usize> = Self::call_u32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __specialized_algorithm<_Ranges0, _Ranges1> {
    pub _empty: u8,
    pub _of: PhantomData<(_Ranges0, _Ranges1)>,
}

pub type SpecializedAlgorithmCopy = __specialized_algorithm<
    __iterator_pair<__bit_iterator<VectorBool, true>>,
    __single_iterator<__bit_iterator<VectorBool, false, *mut usize>>,
>;

impl __specialized_algorithm<__iterator_pair<BitIteratorBitset>, __single_iterator<BitIteratorBitset>> {
    #[inline]
    pub unsafe fn __aligned_impl(
        mut __first: BitIteratorBitset,
        __last: BitIteratorBitset,
        mut __result: BitIteratorBitset,
    ) -> BitIteratorBitset {
        let bits_per_word: i32 = 64;
        let mut n = sub_bitset(__last, __first);
        if n > 0 {
            // do first word
            if __first.__ctz != 0 {
                let clz = (bits_per_word as u32).wrapping_sub(__first.__ctz);
                let dn = (clz as isize).min(n);
                n = n.wrapping_sub(dn);
                let m = __middle_mask(clz.wrapping_sub(dn as u32), __first.__ctz);
                let b = *__first.__seg & m;
                *__result.__seg &= !m;
                *__result.__seg |= b;
                __result.__seg =
                    __result.__seg.offset(dn.wrapping_add(__result.__ctz as isize) / bits_per_word as isize);
                __result.__ctz = (dn.wrapping_add(__result.__ctz as isize) % bits_per_word as isize) as u32;
                __first.__seg = __first.__seg.add(1);
                // __first.__ctz_ = 0;
            }
            // __first.__ctz_ == 0;
            // do middle words
            let nw = (n / bits_per_word as isize) as usize;
            copy::<_, _, *mut usize>(__first.__seg, __first.__seg.add(nw), __result.__seg);
            n = n.wrapping_sub((nw as isize).wrapping_mul(bits_per_word as isize));
            __result.__seg = __result.__seg.add(nw);
            // do last word
            if n > 0 {
                __first.__seg = __first.__seg.add(nw);
                let m = __trailing_mask((bits_per_word as isize).wrapping_sub(n) as u32);
                let b = *__first.__seg & m;
                *__result.__seg &= !m;
                *__result.__seg |= b;
                __result.__ctz = n as u32;
            }
        }
        __result
    }

    #[inline]
    pub unsafe fn __unaligned_impl(
        mut __first: BitIteratorBitset,
        __last: BitIteratorBitset,
        mut __result: BitIteratorBitset,
    ) -> BitIteratorBitset {
        let bits_per_word: i32 = 64;
        let mut n = sub_bitset(__last, __first);
        if n > 0 {
            // do first word
            if __first.__ctz != 0 {
                let clz_f = (bits_per_word as u32).wrapping_sub(__first.__ctz);
                let mut dn = (clz_f as isize).min(n);
                n = n.wrapping_sub(dn);
                let mut m = __middle_mask(clz_f.wrapping_sub(dn as u32), __first.__ctz);
                let b = *__first.__seg & m;
                let clz_r = (bits_per_word as u32).wrapping_sub(__result.__ctz);
                let ddn = (dn as usize).min(clz_r as usize);
                m = __middle_mask(clz_r.wrapping_sub(ddn as u32), __result.__ctz);
                *__result.__seg &= !m;
                if __result.__ctz > __first.__ctz {
                    *__result.__seg |= b.wrapping_shl(__result.__ctz.wrapping_sub(__first.__ctz));
                } else {
                    *__result.__seg |= b.wrapping_shr(__first.__ctz.wrapping_sub(__result.__ctz));
                }
                __result.__seg = __result.__seg.add(ddn.wrapping_add(__result.__ctz as usize) / bits_per_word as usize);
                __result.__ctz = (ddn.wrapping_add(__result.__ctz as usize) % bits_per_word as usize) as u32;
                dn = dn.wrapping_sub(ddn as isize);
                if dn > 0 {
                    m = __trailing_mask((bits_per_word as isize).wrapping_sub(dn) as u32);
                    *__result.__seg &= !m;
                    *__result.__seg |= b.wrapping_shr((__first.__ctz as usize).wrapping_add(ddn) as u32);
                    __result.__ctz = dn as u32;
                }
                __first.__seg = __first.__seg.add(1);
                // __first.__ctz_ = 0;
            }
            // __first.__ctz_ == 0;
            // do middle words
            let clz_r = (bits_per_word as u32).wrapping_sub(__result.__ctz);
            let mut m = __leading_mask(__result.__ctz);
            while n >= bits_per_word as isize {
                let b = *__first.__seg;
                *__result.__seg &= !m;
                *__result.__seg |= b.wrapping_shl(__result.__ctz);
                __result.__seg = __result.__seg.add(1);
                *__result.__seg &= m;
                *__result.__seg |= b.wrapping_shr(clz_r);
                n = n.wrapping_sub(bits_per_word as isize);
                __first.__seg = __first.__seg.add(1);
            }
            // do last word
            if n > 0 {
                m = __trailing_mask((bits_per_word as isize).wrapping_sub(n) as u32);
                let b = *__first.__seg & m;
                let mut dn = n.min(clz_r as isize) as usize;
                m = __middle_mask(clz_r.wrapping_sub(dn as u32), __result.__ctz);
                *__result.__seg &= !m;
                *__result.__seg |= b.wrapping_shl(__result.__ctz);
                __result.__seg = __result.__seg.add(dn.wrapping_add(__result.__ctz as usize) / bits_per_word as usize);
                __result.__ctz = (dn.wrapping_add(__result.__ctz as usize) % bits_per_word as usize) as u32;
                n = n.wrapping_sub(dn as isize);
                if n > 0 {
                    m = __trailing_mask((bits_per_word as isize).wrapping_sub(n) as u32);
                    *__result.__seg &= !m;
                    *__result.__seg |= b.wrapping_shr(dn as u32);
                    __result.__ctz = n as u32;
                }
            }
        }
        __result
    }
}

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

rt::forward!(__specialized_algorithm<__iterator_pair<BitIteratorBitset>, __single_iterator<BitIteratorBitset>> as AlignedImpl<__bitset<2, 128>, false, *mut usize>: __aligned_impl(__first: BitIteratorBitset, __last: BitIteratorBitset, __result: BitIteratorBitset) -> BitIteratorBitset = Self::__aligned_impl);
#[cfg(feature = "unittests")]
rt::forward!(SpecializedAlgorithmCopy as AlignedImpl<VectorBool, true, *const usize>: __aligned_impl(__first: __bit_iterator<VectorBool, true>, __last: __bit_iterator<VectorBool, true>, __result: __bit_iterator<VectorBool, false, *mut usize>) -> __bit_iterator<VectorBool, false, *mut usize> = Self::__aligned_impl);
rt::forward!(__specialized_algorithm<__iterator_pair<BitIteratorBitset>, __single_iterator<BitIteratorBitset>> as UnalignedImpl<__bitset<2, 128>, false, *mut usize>: __unaligned_impl(__first: BitIteratorBitset, __last: BitIteratorBitset, __result: BitIteratorBitset) -> BitIteratorBitset = Self::__unaligned_impl);
#[cfg(feature = "unittests")]
rt::forward!(SpecializedAlgorithmCopy as UnalignedImpl<VectorBool, true, *const usize>: __unaligned_impl(__first: __bit_iterator<VectorBool, true>, __last: __bit_iterator<VectorBool, true>, __result: __bit_iterator<VectorBool, false, *mut usize>) -> __bit_iterator<VectorBool, false, *mut usize> = Self::__unaligned_impl);

pub trait AlignedImpl<T, const N: bool, U>: Sized {
    unsafe fn __aligned_impl(
        __first: __bit_iterator<T, N, U>,
        __last: __bit_iterator<T, N, U>,
        __result: __bit_iterator<T, false, *mut usize>,
    ) -> __bit_iterator<T, false, *mut usize>;
}

pub trait UnalignedImpl<T, const N: bool, U>: Sized {
    unsafe fn __unaligned_impl(
        __first: __bit_iterator<T, N, U>,
        __last: __bit_iterator<T, N, U>,
        __result: __bit_iterator<T, false, *mut usize>,
    ) -> __bit_iterator<T, false, *mut usize>;
}

impl<T: Copy, const N: bool, U: Copy> CallWithFirstBitset<__bit_iterator<T, N, U>, __bit_iterator<T, false, *mut usize>>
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
