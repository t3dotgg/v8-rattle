// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/bitset

use crate::imports::__libcpp_verbose_abort;
use crate::lib::algorithm::{UnwrapIterImplBitsetFalse, copy_3, count, fill_n, find_bit_iterator};
use crate::lib::bit::__countr_zero;
use crate::lib::bit_reference::{
    SpecializedAlgorithmBitIteratorIteratorPair, __bit_const_reference, __bit_iterator, __bit_reference, eq,
};
use crate::lib::memory::allocator;
use crate::lib::stdexcept::{__throw_out_of_range_2, __throw_overflow_error};
use crate::lib::string::string;
use crate::opaque::{IteratorPairBitset, SingleIteratorBitset};
use crate::src::copies::lib::bit::{__invert_if_invert, __invert_if_no_invert};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bitset<const N_WORDS: usize, const SIZE: usize> {
    pub __first: [usize; N_WORDS],
}

impl<const N_WORDS: usize, const SIZE: usize> __bitset<N_WORDS, SIZE> {
    #[inline]
    pub unsafe fn __make_ref_mut(&self, __pos: usize) -> __bit_reference<Self> {
        __bit_reference::new(self.__first.p().cast::<usize>().add(__pos / 64), 1 << (__pos % 64))
    }

    #[inline]
    pub unsafe fn __make_ref(&self, __pos: usize) -> __bit_const_reference<Self> {
        __bit_const_reference::new(self.__first.p().cast::<usize>().add(__pos / 64), 1 << (__pos % 64))
    }

    #[inline]
    pub unsafe fn construct(&self) { self.m().__first = [0; N_WORDS]; }
}

impl __bitset<2, 128> {
    #[inline]
    pub unsafe fn __make_iter_mut(&self, __pos: usize) -> __bit_iterator<__bitset<2, 128>, false> {
        __bit_iterator::new(self.__first.p().cast::<usize>().add(__pos / 64), (__pos % 64) as u32)
    }

    #[inline]
    pub unsafe fn __make_iter(&self, __pos: usize) -> __bit_iterator<__bitset<2, 128>, true> {
        __bit_iterator::new(self.__first.p().cast::<usize>().add(__pos / 64), (__pos % 64) as u32)
    }

    #[inline]
    pub unsafe fn to_ullong(&self) -> u64 {
        // Check for overflow if _Size does not fit in unsigned long long
        let e = self.__make_iter(128);
        if !eq(find_bit_iterator(self.__make_iter(size_of::<u64>() * 8), e, true), e) {
            __throw_overflow_error(c"__bitset<_N_words, _Size>::to_ullong overflow error".p());
        }
        // At this point, the effective bitset size (excluding leading zeros) fits in unsigned long long

        // If __storage_type is at least as large as unsigned long long, the result spans only one word
        self.__first[0] as u64
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { __first: [0; 2] } }

    #[inline]
    pub unsafe fn bitand_assign(&self, __v: Ptr<Self>) {
        for __i in 0..2usize {
            *self.__first.p().cast::<usize>().add(__i).m() &= *__v.__first.p().cast::<usize>().add(__i);
        }
    }

    #[inline]
    pub unsafe fn bitor_assign(&self, __v: Ptr<Self>) {
        for __i in 0..2usize {
            *self.__first.p().cast::<usize>().add(__i).m() |= *__v.__first.p().cast::<usize>().add(__i);
        }
    }
}

rt::forward!(__bitset<2, 128> as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bitset_1<const SIZE: usize> {
    pub __first: usize,
}

impl __bitset_1<8> {
    #[inline]
    pub unsafe fn __make_iter(&self, __pos: usize) -> __bit_iterator<__bitset_1<8>, true> {
        // Allow the == case to accommodate the past-the-end iterator.
        if __pos != 64 {
            __bit_iterator::<__bitset_1<8>, true>::new(self.__first.p(), __pos as u32)
        } else {
            __bit_iterator::<__bitset_1<8>, true>::new(self.__first.p().add(1), 0)
        }
    }

    #[inline]
    pub unsafe fn __to_string_no_sparse(&self, ret: Ptr<string>, __zero: i8, __one: i8) {
        *ret.m() = string::with_n(8, __one, rt::zeroed!(allocator<i8>));
        let _r = rt::guard(ret);
        let mut word = __invert_if_invert(self.__first);
        word &= (1 << 8) - 1;
        while word != 0 {
            let pos = __countr_zero(word) as usize;
            *ret.index_mut((8usize - 1).wrapping_sub(pos)).m() = __zero;
            word &= word.wrapping_sub(1);
        }
        core::mem::forget(_r);
    }

    #[inline]
    pub unsafe fn __to_string_sparse(&self, ret: Ptr<string>, __zero: i8, __one: i8) {
        *ret.m() = string::with_n(8, __zero, rt::zeroed!(allocator<i8>));
        let _r = rt::guard(ret);
        let mut word = __invert_if_no_invert(self.__first);
        word &= (1 << 8) - 1;
        while word != 0 {
            let pos = __countr_zero(word) as usize;
            *ret.index_mut((8usize - 1).wrapping_sub(pos)).m() = __one;
            word &= word.wrapping_sub(1);
        }
        core::mem::forget(_r);
    }
}

impl __bitset_1<64> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __first: 0 } }

    #[inline]
    pub unsafe fn bitand_assign(&self, __v: Self) { self.m().__first &= __v.__first; }

    #[inline]
    pub unsafe fn bitor_assign(&self, __v: Self) { self.m().__first |= __v.__first; }

    #[inline]
    pub unsafe fn flip(&self) { self.m().__first ^= !0 >> (64usize - 64); }
}

rt::forward!(__bitset_1<64> as New: new() -> Self = Self::new);

impl<const SIZE: usize> __bitset_1<SIZE> {
    #[inline]
    pub unsafe fn with_u64(__v: u64) -> Self { Self { __first: __v as usize } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bitset<const SIZE: usize, T> {
    pub base: T,
}

rt::derives!([const SIZE: usize, T: Copy] bitset<SIZE, T>, base: T);

impl<const SIZE: usize, const N: usize> bitset<SIZE, __bitset<N, SIZE>> {
    /// 23.3.5.1 constructors:
    #[inline]
    pub unsafe fn construct(&self) { __bitset::<N, SIZE>::construct(self); }

    // element access:
    // TODO(LLVM 25): Remove the opt-out

    #[inline]
    pub unsafe fn index(&self, __p: usize) -> bool {
        rt::check!(
            __p < SIZE,
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"bitset:686: libc++ Hardening assertion __p < _Size failed: bitset::operator[] index out of bounds\n"
                    .as_ptr() as *mut i8
            )
        );
        self.__make_ref(__p).to_bool()
    }

    #[inline]
    pub unsafe fn index_mut(&self, __p: usize) -> __bit_reference<__bitset<N, SIZE>> {
        rt::check!(
            __p < SIZE,
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"bitset:696: libc++ Hardening assertion __p < _Size failed: bitset::operator[] index out of bounds\n"
                    .as_ptr() as *mut i8
            )
        );
        self.__make_ref_mut(__p)
    }

    pub unsafe fn set_with_pos(&self, __pos: usize, __val: bool) -> Ptr<Self> {
        if __pos >= SIZE {
            __throw_out_of_range_2(c"bitset set argument out of range".p());
        }
        Ptr::to(&mut self.index_mut(__pos)).assign(__val);
        self.p()
    }

    pub unsafe fn test(&self, __pos: usize) -> bool {
        if __pos >= SIZE {
            __throw_out_of_range_2(c"bitset test argument out of range".p());
        }
        self.index(__pos)
    }
}

impl<const SIZE: usize, T: Copy> bitset<SIZE, T> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New,
    {
        Self { base: <T as New>::new() }
    }
}

impl bitset<64, __bitset_1<64>> {
    #[inline]
    pub unsafe fn from_u64(__v: u64) -> Self {
        Self {
            base: __bitset_1::with_u64(if size_of::<u64>() * 8 <= 64 {
                __v
            } else {
                __v & 1u64.wrapping_shl(64).wrapping_sub(1)
            }),
        }
    }

    /// 23.3.5.2 bitset operations:
    #[inline]
    pub unsafe fn bitand_assign(&self, __rhs: Self) -> Ptr<Self> {
        __bitset_1::<64>::bitand_assign(self, __rhs.base);
        self.p()
    }

    #[inline]
    pub unsafe fn bitor_assign(&self, __rhs: Self) -> Ptr<Self> {
        __bitset_1::<64>::bitor_assign(self, __rhs.base);
        self.p()
    }

    #[inline]
    pub unsafe fn bitnot(self) -> Self {
        let x = self;
        x.flip();
        x
    }

    #[inline]
    pub unsafe fn flip(&self) -> Ptr<Self> {
        __bitset_1::<64>::flip(self);
        self.p()
    }

    #[inline]
    pub unsafe fn count(self) -> usize { (self.__first as u64).count_ones() as i32 as usize }
}

impl bitset<8, __bitset_1<8>> {
    #[inline]
    pub unsafe fn from_u64(__v: u64) -> Self {
        Self { base: __bitset_1::with_u64(if size_of::<u64>() * 8 <= 8 { __v } else { __v & ((1 << 8) - 1) }) }
    }

    pub unsafe fn to_string(&self, ret: Ptr<string>, __zero: i8, __one: i8) {
        let sparse = (count(self.__make_iter(0), self.__make_iter(8), true) as usize) < 8 / 2;
        if sparse {
            self.__to_string_sparse(ret, __zero, __one);
        } else {
            self.__to_string_no_sparse(ret, __zero, __one);
        }
    }

    #[inline]
    pub unsafe fn to_string_2(&self, ret: Ptr<string>, __zero: i8, __one: i8) { self.to_string(ret, __zero, __one); }
}

impl bitset<128, __bitset<2, 128>> {
    #[inline]
    pub unsafe fn to_ullong(&self) -> u64 { __bitset::<2, 128>::to_ullong(self) }

    #[inline]
    pub unsafe fn bitand_assign(&self, __rhs: Ptr<Self>) -> Ptr<Self> {
        __bitset::<2, 128>::bitand_assign(self, __rhs.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn bitor_assign(&self, __rhs: Ptr<Self>) -> Ptr<Self> {
        __bitset::<2, 128>::bitor_assign(self, __rhs.cast());
        self.p()
    }

    pub unsafe fn shr_assign(&self, mut __pos: usize) -> Ptr<Self> {
        __pos = __pos.min(128);
        copy_3::<
            _,
            _,
            SpecializedAlgorithmBitIteratorIteratorPair<IteratorPairBitset, SingleIteratorBitset>,
            UnwrapIterImplBitsetFalse,
        >(self.__make_iter_mut(__pos), self.__make_iter_mut(128), self.__make_iter_mut(0));
        fill_n(self.__make_iter_mut(128usize.wrapping_sub(__pos)), __pos, Ptr::to(&mut false));
        self.p()
    }

    #[inline]
    pub unsafe fn set(&self) -> Ptr<Self> {
        fill_n::<_, usize, _>(self.__make_iter_mut(0), 128, Ptr::to(&mut true));
        self.p()
    }

    pub unsafe fn reset(&self, __pos: usize) -> Ptr<Self> {
        if __pos >= 128 {
            __throw_out_of_range_2(c"bitset reset argument out of range".p());
        }
        Ptr::to(&mut self.index_mut(__pos)).assign(false);
        self.p()
    }

    #[inline]
    pub unsafe fn shr(self, __pos: usize) -> Self {
        let r = self;
        r.shr_assign(__pos);
        r
    }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

rt::forward!(bitset<128, __bitset<2, 128>> as BitandAssign<Ptr<bitset<128, __bitset<2, 128>>>>: bitand_assign(&self, __rhs: Ptr<bitset<128, __bitset<2, 128>>>) -> Ptr<bitset<128, __bitset<2, 128>>> = Self::bitand_assign);
rt::forward!(bitset<64, __bitset_1<64>> as BitandAssign<bitset<64, __bitset_1<64>>>: bitand_assign(&self, __rhs: Self) -> Ptr<bitset<64, __bitset_1<64>>> = Self::bitand_assign);

pub trait BitandAssign<T>: Sized {
    unsafe fn bitand_assign(&self, __rhs: T) -> Ptr<Self>;
}

#[inline]
pub unsafe fn bitand<const SIZE: usize, T: Copy, U: Copy>(__x: bitset<SIZE, T>, __y: U) -> bitset<SIZE, T>
where
    bitset<SIZE, T>: BitandAssign<U>,
{
    let r = __x;
    <bitset<SIZE, T> as BitandAssign<U>>::bitand_assign(&r, __y);
    r
}
