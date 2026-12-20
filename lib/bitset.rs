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
use crate::lib::algorithm::{UnwrapIterImplFalse, copy_2, count, fill_n, find_bit_iterator};
use crate::lib::bit::__countr_zero;
use crate::lib::bit_reference::{
    BitIterator1, BitIterator2IsConst, BitIterator2NoIsConst, BitReference2, SpecializedAlgorithmBitset,
    __bit_const_reference, __bit_reference, eq,
};
use crate::lib::memory::allocator;
use crate::lib::stdexcept::{__throw_out_of_range_2, __throw_overflow_error};
use crate::lib::string::basic_string;
use crate::src::copies::lib::bit::{__invert_if_invert, __invert_if_no_invert};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bitset<const N_WORDS: usize, const SIZE: usize> {
    pub __first: [usize; N_WORDS],
}

impl<const N_WORDS: usize, const SIZE: usize> __bitset<N_WORDS, SIZE> {
    #[inline]
    pub unsafe fn __make_ref(this: *mut Self, __pos: usize) -> __bit_reference<Self> {
        __bit_reference::<__bitset<N_WORDS, SIZE>>::new(
            (&raw mut (*this).__first as *mut usize).add(__pos / 64),
            1 << (__pos % 64),
        )
    }

    #[inline]
    pub unsafe fn __make_ref_const(this: *const Self, __pos: usize) -> __bit_const_reference<Self> {
        __bit_const_reference::<__bitset<N_WORDS, SIZE>>::new(
            (&raw const (*this).__first as *const usize).add(__pos / 64),
            1 << (__pos % 64),
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) { (*this).__first = [0; N_WORDS]; }
}

impl __bitset<2, 128> {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __pos: usize) -> BitIterator2NoIsConst {
        BitIterator2NoIsConst::new((&raw mut (*this).__first as *mut usize).add(__pos / 64), (__pos % 64) as u32)
    }

    #[inline]
    pub unsafe fn __make_iter_const(this: *const Self, __pos: usize) -> BitIterator2IsConst {
        BitIterator2IsConst::new((&raw const (*this).__first as *const usize).add(__pos / 64), (__pos % 64) as u32)
    }

    #[inline]
    pub unsafe fn to_ullong(this: *const Self) -> u64 {
        // Check for overflow if _Size does not fit in unsigned long long
        let e = Self::__make_iter_const(this, 128);
        if !eq::<__bitset<2, 128>>(
            find_bit_iterator::<__bitset<2, 128>>(Self::__make_iter_const(this, size_of::<u64>() * 8), e, true),
            e,
        ) {
            __throw_overflow_error(c"__bitset<_N_words, _Size>::to_ullong overflow error".as_ptr());
        }
        // At this point, the effective bitset size (excluding leading zeros) fits in unsigned long long

        // If __storage_type is at least as large as unsigned long long, the result spans only one word
        (*this).__first[0] as u64
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { __first: [0; 2] } }

    #[inline]
    pub unsafe fn bitand_assign(this: *mut Self, __v: *const Self) {
        for __i in 0..2usize {
            *(&raw mut (*this).__first as *mut usize).add(__i) &= *(&raw const (*__v).__first as *const usize).add(__i);
        }
    }

    #[inline]
    pub unsafe fn bitor_assign(this: *mut Self, __v: *const Self) {
        for __i in 0..2usize {
            *(&raw mut (*this).__first as *mut usize).add(__i) |= *(&raw const (*__v).__first as *const usize).add(__i);
        }
    }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

impl New for __bitset<2, 128> {
    #[inline(always)]
    unsafe fn new() -> Self { __bitset::<2, 128>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bitset1<const SIZE: usize> {
    pub __first: usize,
}

impl Bitset1<8> {
    #[inline]
    pub unsafe fn __make_iter(this: *const Self, __pos: usize) -> BitIterator1 {
        // Allow the == case to accommodate the past-the-end iterator.
        if __pos != 64 {
            BitIterator1::new(&raw const (*this).__first, __pos as u32)
        } else {
            BitIterator1::new((&raw const (*this).__first).add(1), 0)
        }
    }

    #[inline]
    pub unsafe fn __to_string_no_sparse(ret: *mut basic_string<i8>, this: *const Self, __zero: i8, __one: i8) {
        <basic_string<i8>>::construct_with_n(ret, 8, __one, rt::zeroed!(allocator<i8>));
        let _r = rt::guard(ret);
        let mut word = __invert_if_invert((*this).__first);
        word &= (1 << 8) - 1;
        while word != 0 {
            let pos = __countr_zero(word) as usize;
            *<basic_string<i8>>::index_mut(ret, (8usize - 1).wrapping_sub(pos)) = __zero;
            word &= word.wrapping_sub(1);
        }
        core::mem::forget(_r);
    }

    #[inline]
    pub unsafe fn __to_string_sparse(ret: *mut basic_string<i8>, this: *const Self, __zero: i8, __one: i8) {
        <basic_string<i8>>::construct_with_n(ret, 8, __zero, rt::zeroed!(allocator<i8>));
        let _r = rt::guard(ret);
        let mut word = __invert_if_no_invert((*this).__first);
        word &= (1 << 8) - 1;
        while word != 0 {
            let pos = __countr_zero(word) as usize;
            *<basic_string<i8>>::index_mut(ret, (8usize - 1).wrapping_sub(pos)) = __one;
            word &= word.wrapping_sub(1);
        }
        core::mem::forget(_r);
    }
}

impl Bitset1<64> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __first: 0 } }

    #[inline]
    pub unsafe fn bitand_assign(this: *mut Self, __v: Self) { (*this).__first &= __v.__first; }

    #[inline]
    pub unsafe fn bitor_assign(this: *mut Self, __v: Self) { (*this).__first |= __v.__first; }

    #[inline]
    pub unsafe fn flip(this: *mut Self) { (*this).__first ^= !0 >> (64usize - 64); }
}

impl New for Bitset1<64> {
    #[inline(always)]
    unsafe fn new() -> Self { Bitset1::<64>::new() }
}

impl<const SIZE: usize> Bitset1<SIZE> {
    #[inline]
    pub unsafe fn with_v(__v: u64) -> Self { Self { __first: __v as usize } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bitset<const SIZE: usize, T> {
    pub base: T,
}

pub type Bitset1146 = bitset<1146, __bitset<18, 1146>>;

pub type Bitset128 = bitset<128, __bitset<2, 128>>;

pub type Bitset16383 = bitset<16383, __bitset<256, 16383>>;

pub type Bitset64 = bitset<64, Bitset1<64>>;

pub type Bitset8 = bitset<8, Bitset1<8>>;

impl<const SIZE: usize, const N: usize> bitset<SIZE, __bitset<N, SIZE>> {
    /// 23.3.5.1 constructors:
    #[inline]
    pub unsafe fn construct(this: *mut Self) { __bitset::<N, SIZE>::construct(this as *mut __bitset<N, SIZE>); }

    // element access:
    // TODO(LLVM 25): Remove the opt-out

    #[inline]
    pub unsafe fn index(this: *const Self, __p: usize) -> bool {
        rt::check!(
            __p < SIZE,
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"bitset:686: libc++ Hardening assertion __p < _Size failed: bitset::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __bitset::<N, SIZE>::__make_ref_const(this as *const __bitset<N, SIZE>, __p).to_bool()
    }

    #[inline]
    pub unsafe fn index_mut(this: *mut Self, __p: usize) -> __bit_reference<__bitset<N, SIZE>> {
        rt::check!(
            __p < SIZE,
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"bitset:696: libc++ Hardening assertion __p < _Size failed: bitset::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __bitset::<N, SIZE>::__make_ref(this as *mut __bitset<N, SIZE>, __p)
    }

    pub unsafe fn set_with_pos(this: *mut Self, __pos: usize, __val: bool) -> *mut Self {
        if __pos >= SIZE {
            __throw_out_of_range_2(c"bitset set argument out of range".as_ptr());
        }
        __bit_reference::<__bitset<N, SIZE>>::assign(&mut Self::index_mut(this, __pos), __val);
        this
    }

    pub unsafe fn test(this: *const Self, __pos: usize) -> bool {
        if __pos >= SIZE {
            __throw_out_of_range_2(c"bitset test argument out of range".as_ptr());
        }
        Self::index(this, __pos)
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

impl Bitset64 {
    #[inline]
    pub unsafe fn from_u64(__v: u64) -> Self {
        Self {
            base: Bitset1::<64>::with_v(if size_of::<u64>() * 8 <= 64 {
                __v
            } else {
                __v & 1u64.wrapping_shl(64).wrapping_sub(1)
            }),
        }
    }

    /// 23.3.5.2 bitset operations:
    #[inline]
    pub unsafe fn bitand_assign(this: *mut Self, __rhs: Self) -> *mut Self {
        Bitset1::<64>::bitand_assign(this as *mut Bitset1<64>, __rhs.base);
        this
    }

    #[inline]
    pub unsafe fn bitor_assign(this: *mut Self, __rhs: Self) -> *mut Self {
        Bitset1::<64>::bitor_assign(this as *mut Bitset1<64>, __rhs.base);
        this
    }

    #[inline]
    pub unsafe fn bitnot(self) -> Self {
        let mut x = self;
        Self::flip(&raw mut x);
        x
    }

    #[inline]
    pub unsafe fn flip(this: *mut Self) -> *mut Self {
        Bitset1::<64>::flip(this as *mut Bitset1<64>);
        this
    }

    #[inline]
    pub unsafe fn count(self) -> usize { (self.base.__first as u64).count_ones() as i32 as usize }
}

impl Bitset8 {
    #[inline]
    pub unsafe fn from_u64(__v: u64) -> Self {
        Self { base: Bitset1::<8>::with_v(if size_of::<u64>() * 8 <= 8 { __v } else { __v & ((1 << 8) - 1) }) }
    }

    pub unsafe fn to_string(ret: *mut basic_string<i8>, this: *const Self, __zero: i8, __one: i8) {
        let sparse = (count::<BitIterator1, bool>(
            Bitset1::<8>::__make_iter(this as *const Bitset1<8>, 0),
            Bitset1::<8>::__make_iter(this as *const Bitset1<8>, 8),
            true,
        ) as usize)
            < 8 / 2;
        if sparse {
            Bitset1::<8>::__to_string_sparse(ret, this as *const Bitset1<8>, __zero, __one);
        } else {
            Bitset1::<8>::__to_string_no_sparse(ret, this as *const Bitset1<8>, __zero, __one);
        }
    }

    #[inline]
    pub unsafe fn to_string_2(ret: *mut basic_string<i8>, this: *const Self, __zero: i8, __one: i8) {
        Self::to_string(ret, this, __zero, __one);
    }
}

impl Bitset128 {
    #[inline]
    pub unsafe fn to_ullong(this: *const Self) -> u64 { __bitset::<2, 128>::to_ullong(this as *const __bitset<2, 128>) }

    #[inline]
    pub unsafe fn bitand_assign(this: *mut Self, __rhs: *const Self) -> *mut Self {
        __bitset::<2, 128>::bitand_assign(this as *mut __bitset<2, 128>, __rhs as *const __bitset<2, 128>);
        this
    }

    #[inline]
    pub unsafe fn bitor_assign(this: *mut Self, __rhs: *const Self) -> *mut Self {
        __bitset::<2, 128>::bitor_assign(this as *mut __bitset<2, 128>, __rhs as *const __bitset<2, 128>);
        this
    }

    pub unsafe fn shr_assign(this: *mut Self, mut __pos: usize) -> *mut Self {
        __pos = __pos.min(128);
        copy_2::<
            BitIterator2NoIsConst,
            BitIterator2NoIsConst,
            SpecializedAlgorithmBitset,
            UnwrapIterImplFalse<BitIterator2NoIsConst>,
        >(
            __bitset::<2, 128>::__make_iter(this as *mut __bitset<2, 128>, __pos),
            __bitset::<2, 128>::__make_iter(this as *mut __bitset<2, 128>, 128),
            __bitset::<2, 128>::__make_iter(this as *mut __bitset<2, 128>, 0),
        );
        fill_n::<BitIterator2NoIsConst, usize, bool>(
            __bitset::<2, 128>::__make_iter(this as *mut __bitset<2, 128>, 128usize.wrapping_sub(__pos)),
            __pos,
            &false,
        );
        this
    }

    #[inline]
    pub unsafe fn set(this: *mut Self) -> *mut Self {
        fill_n::<BitIterator2NoIsConst, usize, bool>(
            __bitset::<2, 128>::__make_iter(this as *mut __bitset<2, 128>, 0),
            128,
            &true,
        );
        this
    }

    pub unsafe fn reset(this: *mut Self, __pos: usize) -> *mut Self {
        if __pos >= 128 {
            __throw_out_of_range_2(c"bitset reset argument out of range".as_ptr());
        }
        BitReference2::assign(&mut Self::index_mut(this, __pos), false);
        this
    }

    #[inline]
    pub unsafe fn shr(self, __pos: usize) -> Self {
        let mut r = self;
        Self::shr_assign(&raw mut r, __pos);
        r
    }
}

pub trait BitandAssign<T>: Sized {
    unsafe fn bitand_assign(this: *mut Self, __rhs: T) -> *mut Self;
}

impl BitandAssign<*const Bitset128> for Bitset128 {
    #[inline(always)]
    unsafe fn bitand_assign(this: *mut Self, __rhs: *const Self) -> *mut Self { Bitset128::bitand_assign(this, __rhs) }
}

impl BitandAssign<Bitset64> for Bitset64 {
    #[inline(always)]
    unsafe fn bitand_assign(this: *mut Self, __rhs: Self) -> *mut Self { Bitset64::bitand_assign(this, __rhs) }
}

#[inline]
pub unsafe fn bitand<const SIZE: usize, T: Copy, U: Copy>(__x: bitset<SIZE, T>, __y: U) -> bitset<SIZE, T>
where
    bitset<SIZE, T>: BitandAssign<U>,
{
    let mut r = __x;
    <bitset<SIZE, T> as BitandAssign<U>>::bitand_assign(&raw mut r, __y);
    r
}
