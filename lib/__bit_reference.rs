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

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__memory::pointer_traits::__to_address_usize;
use crate::src::copies::lib::__algorithm::copy::copy_usize_ptr_usize_ptr;
use crate::src::copies::lib::__algorithm::fill_n::__fill_n_usize_ptr_usize_usize_0;
use crate::src::copies::lib::__algorithm::in_out_result::__in_out_result_2832;

// Creates a mask of type `_StorageType` with a specified number of leading zeros (__clz) and sets all remaining
// bits to one.
#[inline]
pub unsafe fn __trailing_mask_usize(__clz: u32) -> usize { (!0usize).wrapping_shr(__clz) }

// Creates a mask of type `_StorageType` with a specified number of trailing zeros (__ctz) and sets all remaining
// bits to one.
#[inline]
pub unsafe fn __leading_mask_usize(__ctz: u32) -> usize { (!0usize).wrapping_shl(__ctz) }

// Creates a mask of type `_StorageType` with a specified number of leading zeros (__clz), a specified number of
// trailing zeros (__ctz), and sets all bits in between to one.
#[inline]
pub unsafe fn __middle_mask_usize(__clz: u32, __ctz: u32) -> usize {
    __leading_mask_usize(__ctz) & __trailing_mask_usize(__clz)
}

// This function is designed to operate correctly even for smaller integral types like `uint8_t`, `uint16_t`,
// or `unsigned short`.
// See https://github.com/llvm/llvm-project/pull/122410.
#[inline]
pub unsafe fn __fill_masked_range_usize_ptr(__word: *mut usize, __clz: u32, __ctz: u32, __fill_val: bool) {
    rt::check!((__ctz.wrapping_add(__clz) as usize) < size_of::<usize>() * 8, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__bit_reference:112: libc++ Hardening assertion __ctz + __clz < sizeof(_StorageType) * 8 failed: __fill_masked_range called with invalid range\n".as_ptr()));
    let m = __middle_mask_usize(__clz, __ctz);
    if __fill_val {
        *__word |= m;
    } else {
        *__word &= !m;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bit_reference___bitset_18_1146_1 {
    pub __seg_: *mut usize,
    pub __mask_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bit_reference___bitset_2_128_1 {
    pub __seg_: *mut usize,
    pub __mask_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bit_reference_vector_bool_1 {
    pub __seg_: *mut usize,
    pub __mask_: usize,
}

impl __bit_reference___bitset_2_128_1 {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { (*self.__seg_ & self.__mask_) != 0 }
}

impl __bit_reference_vector_bool_1 {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { (*self.__seg_ & self.__mask_) != 0 }
}

impl __bit_reference___bitset_18_1146_1 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __x: bool) -> *mut Self {
        if __x {
            *(*this).__seg_ |= (*this).__mask_;
        } else {
            *(*this).__seg_ &= !(*this).__mask_;
        }
        this
    }
}

impl __bit_reference___bitset_2_128_1 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __x: bool) -> *mut Self {
        if __x {
            *(*this).__seg_ |= (*this).__mask_;
        } else {
            *(*this).__seg_ &= !(*this).__mask_;
        }
        this
    }
}

impl __bit_reference_vector_bool_1 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __x: bool) -> *mut Self {
        if __x {
            *(*this).__seg_ |= (*this).__mask_;
        } else {
            *(*this).__seg_ &= !(*this).__mask_;
        }
        this
    }
}

impl __bit_reference___bitset_18_1146_1 {
    #[inline]
    pub unsafe fn new(__s: *mut usize, __m: usize) -> Self { Self { __seg_: __s, __mask_: __m } }
}

impl __bit_reference___bitset_2_128_1 {
    #[inline]
    pub unsafe fn new(__s: *mut usize, __m: usize) -> Self { Self { __seg_: __s, __mask_: __m } }
}

impl __bit_reference_vector_bool_1 {
    #[inline]
    pub unsafe fn new(__s: *mut usize, __m: usize) -> Self { Self { __seg_: __s, __mask_: __m } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bit_const_reference___bitset_18_1146 {
    pub __seg_: *const usize,
    pub __mask_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bit_const_reference_vector_bool {
    pub __seg_: *const usize,
    pub __mask_: usize,
}

impl __bit_const_reference___bitset_18_1146 {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { (*self.__seg_ & self.__mask_) != 0 }
}

impl __bit_const_reference_vector_bool {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { (*self.__seg_ & self.__mask_) != 0 }
}

impl __bit_const_reference___bitset_18_1146 {
    #[inline]
    pub unsafe fn new(__s: *const usize, __m: usize) -> Self { Self { __seg_: __s, __mask_: __m } }
}

impl __bit_const_reference_vector_bool {
    #[inline]
    pub unsafe fn new(__s: *const usize, __m: usize) -> Self { Self { __seg_: __s, __mask_: __m } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bit_iterator___bitset_1_8_1 {
    pub __seg_: *const usize,
    pub __ctz_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bit_iterator___bitset_2_128_0 {
    pub __seg_: *mut usize,
    pub __ctz_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bit_iterator___bitset_2_128_1 {
    pub __seg_: *const usize,
    pub __ctz_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bit_iterator_vector_bool_0 {
    pub __seg_: *mut usize,
    pub __ctz_: u32,
}

impl __bit_iterator___bitset_2_128_0 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, mut __n: isize) -> *mut Self {
        if __n >= 0 {
            (*this).__seg_ = (*this).__seg_.offset(__n.wrapping_add((*this).__ctz_ as isize) / 64);
        } else {
            (*this).__seg_ =
                (*this).__seg_.offset(__n.wrapping_sub(64).wrapping_add((*this).__ctz_ as isize).wrapping_add(1) / 64);
        }
        __n &= (64u32 - 1) as isize;
        (*this).__ctz_ = (__n.wrapping_add((*this).__ctz_ as isize) % 64) as u32;
        this
    }
}

impl __bit_iterator___bitset_2_128_1 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, mut __n: isize) -> *mut Self {
        if __n >= 0 {
            (*this).__seg_ = (*this).__seg_.offset(__n.wrapping_add((*this).__ctz_ as isize) / 64);
        } else {
            (*this).__seg_ =
                (*this).__seg_.offset(__n.wrapping_sub(64).wrapping_add((*this).__ctz_ as isize).wrapping_add(1) / 64);
        }
        __n &= (64u32 - 1) as isize;
        (*this).__ctz_ = (__n.wrapping_add((*this).__ctz_ as isize) % 64) as u32;
        this
    }
}

impl __bit_iterator_vector_bool_0 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, mut __n: isize) -> *mut Self {
        if __n >= 0 {
            (*this).__seg_ = (*this).__seg_.offset(__n.wrapping_add((*this).__ctz_ as isize) / 64);
        } else {
            (*this).__seg_ =
                (*this).__seg_.offset(__n.wrapping_sub(64).wrapping_add((*this).__ctz_ as isize).wrapping_add(1) / 64);
        }
        __n &= (64u32 - 1) as isize;
        (*this).__ctz_ = (__n.wrapping_add((*this).__ctz_ as isize) % 64) as u32;
        this
    }
}

impl __bit_iterator___bitset_2_128_0 {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut t = self;
        Self::op_add_assign(&raw mut t, __n);
        t
    }
}

impl __bit_iterator___bitset_2_128_1 {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut t = self;
        Self::op_add_assign(&raw mut t, __n);
        t
    }
}

impl __bit_iterator_vector_bool_0 {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut t = self;
        Self::op_add_assign(&raw mut t, __n);
        t
    }
}

#[inline]
pub unsafe fn op_sub(__x: __bit_iterator___bitset_1_8_1, __y: __bit_iterator___bitset_1_8_1) -> isize {
    rt::ptr_diff(__x.__seg_, __y.__seg_)
        .wrapping_mul(64)
        .wrapping_add(__x.__ctz_ as isize)
        .wrapping_sub(__y.__ctz_ as isize)
}

#[inline]
pub unsafe fn op_sub___bit_iterator___bitset_2_128_1_ref(
    __x: __bit_iterator___bitset_2_128_1,
    __y: __bit_iterator___bitset_2_128_1,
) -> isize {
    rt::ptr_diff(__x.__seg_, __y.__seg_)
        .wrapping_mul(64)
        .wrapping_add(__x.__ctz_ as isize)
        .wrapping_sub(__y.__ctz_ as isize)
}

#[inline]
pub unsafe fn op_sub___bit_iterator___bitset_2_128_0_ref(
    __x: __bit_iterator___bitset_2_128_0,
    __y: __bit_iterator___bitset_2_128_0,
) -> isize {
    rt::ptr_diff(__x.__seg_, __y.__seg_)
        .wrapping_mul(64)
        .wrapping_add(__x.__ctz_ as isize)
        .wrapping_sub(__y.__ctz_ as isize)
}

#[inline]
pub unsafe fn op_eq(__x: __bit_iterator___bitset_2_128_1, __y: __bit_iterator___bitset_2_128_1) -> bool {
    __x.__seg_ == __y.__seg_ && __x.__ctz_ == __y.__ctz_
}

impl __bit_iterator___bitset_1_8_1 {
    #[inline]
    pub unsafe fn new(__s: *const usize, __ctz: u32) -> Self { Self { __seg_: __s, __ctz_: __ctz } }
}

impl __bit_iterator___bitset_2_128_0 {
    #[inline]
    pub unsafe fn new(__s: *mut usize, __ctz: u32) -> Self { Self { __seg_: __s, __ctz_: __ctz } }
}

impl __bit_iterator___bitset_2_128_1 {
    #[inline]
    pub unsafe fn new(__s: *const usize, __ctz: u32) -> Self { Self { __seg_: __s, __ctz_: __ctz } }
}

impl __bit_iterator_vector_bool_0 {
    #[inline]
    pub unsafe fn new(__s: *mut usize, __ctz: u32) -> Self { Self { __seg_: __s, __ctz_: __ctz } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __specialized_algorithm___fill_n_2e3a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __specialized_algorithm___fill_n_105e {
    pub _empty: u8,
}

impl __specialized_algorithm___fill_n_2e3a {
    #[inline]
    pub unsafe fn __impl_0(mut __first: __bit_iterator___bitset_2_128_0, mut __n: usize) {
        let bits_per_word: i32 = 64;
        // do first partial word
        if __first.__ctz_ != 0 {
            let clz_f = (bits_per_word as u32).wrapping_sub(__first.__ctz_) as usize;
            let dn: usize = clz_f.min(__n);
            __fill_masked_range_usize_ptr(
                __to_address_usize(__first.__seg_),
                clz_f.wrapping_sub(dn) as u32,
                __first.__ctz_,
                false,
            );
            __n = __n.wrapping_sub(dn);
            __first.__seg_ = __first.__seg_.add(1);
        }
        // do middle whole words
        let nw: usize = __n / bits_per_word as usize;
        __fill_n_usize_ptr_usize_usize_0(__to_address_usize(__first.__seg_), nw, &0);
        __n = __n.wrapping_sub(nw.wrapping_mul(bits_per_word as usize));
        // do last partial word
        if __n > 0 {
            __first.__seg_ = __first.__seg_.add(nw);
            __fill_masked_range_usize_ptr(
                __to_address_usize(__first.__seg_),
                (bits_per_word as usize).wrapping_sub(__n) as u32,
                0,
                false,
            );
        }
    }

    #[inline]
    pub unsafe fn __impl_1(mut __first: __bit_iterator___bitset_2_128_0, mut __n: usize) {
        let bits_per_word: i32 = 64;
        // do first partial word
        if __first.__ctz_ != 0 {
            let clz_f = (bits_per_word as u32).wrapping_sub(__first.__ctz_) as usize;
            let dn: usize = clz_f.min(__n);
            __fill_masked_range_usize_ptr(
                __to_address_usize(__first.__seg_),
                clz_f.wrapping_sub(dn) as u32,
                __first.__ctz_,
                true,
            );
            __n = __n.wrapping_sub(dn);
            __first.__seg_ = __first.__seg_.add(1);
        }
        // do middle whole words
        let nw: usize = __n / bits_per_word as usize;
        __fill_n_usize_ptr_usize_usize_0(__to_address_usize(__first.__seg_), nw, &usize::MAX);
        __n = __n.wrapping_sub(nw.wrapping_mul(bits_per_word as usize));
        // do last partial word
        if __n > 0 {
            __first.__seg_ = __first.__seg_.add(nw);
            __fill_masked_range_usize_ptr(
                __to_address_usize(__first.__seg_),
                (bits_per_word as usize).wrapping_sub(__n) as u32,
                0,
                true,
            );
        }
    }
}

impl __specialized_algorithm___fill_n_105e {
    #[inline]
    pub unsafe fn __impl_0(mut __first: __bit_iterator_vector_bool_0, mut __n: usize) {
        let bits_per_word: i32 = 64;
        // do first partial word
        if __first.__ctz_ != 0 {
            let clz_f = (bits_per_word as u32).wrapping_sub(__first.__ctz_) as usize;
            let dn: usize = clz_f.min(__n);
            __fill_masked_range_usize_ptr(
                __to_address_usize(__first.__seg_),
                clz_f.wrapping_sub(dn) as u32,
                __first.__ctz_,
                false,
            );
            __n = __n.wrapping_sub(dn);
            __first.__seg_ = __first.__seg_.add(1);
        }
        // do middle whole words
        let nw: usize = __n / bits_per_word as usize;
        __fill_n_usize_ptr_usize_usize_0(__to_address_usize(__first.__seg_), nw, &0);
        __n = __n.wrapping_sub(nw.wrapping_mul(bits_per_word as usize));
        // do last partial word
        if __n > 0 {
            __first.__seg_ = __first.__seg_.add(nw);
            __fill_masked_range_usize_ptr(
                __to_address_usize(__first.__seg_),
                (bits_per_word as usize).wrapping_sub(__n) as u32,
                0,
                false,
            );
        }
    }

    #[inline]
    pub unsafe fn __impl_1(mut __first: __bit_iterator_vector_bool_0, mut __n: usize) {
        let bits_per_word: i32 = 64;
        // do first partial word
        if __first.__ctz_ != 0 {
            let clz_f = (bits_per_word as u32).wrapping_sub(__first.__ctz_) as usize;
            let dn: usize = clz_f.min(__n);
            __fill_masked_range_usize_ptr(
                __to_address_usize(__first.__seg_),
                clz_f.wrapping_sub(dn) as u32,
                __first.__ctz_,
                true,
            );
            __n = __n.wrapping_sub(dn);
            __first.__seg_ = __first.__seg_.add(1);
        }
        // do middle whole words
        let nw: usize = __n / bits_per_word as usize;
        __fill_n_usize_ptr_usize_usize_0(__to_address_usize(__first.__seg_), nw, &usize::MAX);
        __n = __n.wrapping_sub(nw.wrapping_mul(bits_per_word as usize));
        // do last partial word
        if __n > 0 {
            __first.__seg_ = __first.__seg_.add(nw);
            __fill_masked_range_usize_ptr(
                __to_address_usize(__first.__seg_),
                (bits_per_word as usize).wrapping_sub(__n) as u32,
                0,
                true,
            );
        }
    }
}

impl __specialized_algorithm___fill_n_2e3a {
    #[inline]
    pub unsafe fn call_usize_bool(
        __first: __bit_iterator___bitset_2_128_0,
        __n: usize,
        __value: *const bool,
    ) -> __bit_iterator___bitset_2_128_0 {
        if __n <= 0 {
            return __first;
        }
        if *__value {
            Self::__impl_1(__first, __n);
        } else {
            Self::__impl_0(__first, __n);
        }
        __first.op_add(__n as isize)
    }
}

impl __specialized_algorithm___fill_n_105e {
    #[inline]
    pub unsafe fn call_usize_bool(
        __first: __bit_iterator_vector_bool_0,
        __n: usize,
        __value: *const bool,
    ) -> __bit_iterator_vector_bool_0 {
        if __n <= 0 {
            return __first;
        }
        if *__value {
            Self::__impl_1(__first, __n);
        } else {
            Self::__impl_0(__first, __n);
        }
        __first.op_add(__n as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __specialized_algorithm___copy_e852 {
    pub _empty: u8,
}

impl __specialized_algorithm___copy_e852 {
    #[inline]
    pub unsafe fn __aligned_impl(
        mut __first: __bit_iterator___bitset_2_128_0,
        __last: __bit_iterator___bitset_2_128_0,
        mut __result: __bit_iterator___bitset_2_128_0,
    ) -> __bit_iterator___bitset_2_128_0 {
        let bits_per_word: i32 = 64;
        let mut n = op_sub___bit_iterator___bitset_2_128_0_ref(__last, __first);
        if n > 0 {
            // do first word
            if __first.__ctz_ != 0 {
                let clz: u32 = (bits_per_word as u32).wrapping_sub(__first.__ctz_);
                let dn: isize = (clz as isize).min(n);
                n = n.wrapping_sub(dn);
                let m = __middle_mask_usize(clz.wrapping_sub(dn as u32), __first.__ctz_);
                let b: usize = *__first.__seg_ & m;
                *__result.__seg_ &= !m;
                *__result.__seg_ |= b;
                __result.__seg_ =
                    __result.__seg_.offset(dn.wrapping_add(__result.__ctz_ as isize) / bits_per_word as isize);
                __result.__ctz_ = (dn.wrapping_add(__result.__ctz_ as isize) % bits_per_word as isize) as u32;
                __first.__seg_ = __first.__seg_.add(1);
            }
            // __first.__ctz_ == 0;
            // do middle words
            let nw = (n / bits_per_word as isize) as usize;
            copy_usize_ptr_usize_ptr(
                __to_address_usize(__first.__seg_),
                __to_address_usize(__first.__seg_.add(nw)),
                __to_address_usize(__result.__seg_),
            );
            n = (n as usize).wrapping_sub(nw.wrapping_mul(bits_per_word as usize)) as isize;
            __result.__seg_ = __result.__seg_.add(nw);
            // do last word
            if n > 0 {
                __first.__seg_ = __first.__seg_.add(nw);
                let m_2 = __trailing_mask_usize((bits_per_word as isize).wrapping_sub(n) as u32);
                let b_2: usize = *__first.__seg_ & m_2;
                *__result.__seg_ &= !m_2;
                *__result.__seg_ |= b_2;
                __result.__ctz_ = n as u32;
            }
        }
        __result
    }

    #[inline]
    pub unsafe fn __unaligned_impl(
        mut __first: __bit_iterator___bitset_2_128_0,
        __last: __bit_iterator___bitset_2_128_0,
        mut __result: __bit_iterator___bitset_2_128_0,
    ) -> __bit_iterator___bitset_2_128_0 {
        let bits_per_word: i32 = 64;
        let mut n = op_sub___bit_iterator___bitset_2_128_0_ref(__last, __first);
        if n > 0 {
            // do first word
            if __first.__ctz_ != 0 {
                let clz_f: u32 = (bits_per_word as u32).wrapping_sub(__first.__ctz_);
                let mut dn: isize = (clz_f as isize).min(n);
                n = n.wrapping_sub(dn);
                let mut m = __middle_mask_usize(clz_f.wrapping_sub(dn as u32), __first.__ctz_);
                let b: usize = *__first.__seg_ & m;
                let clz_r: u32 = (bits_per_word as u32).wrapping_sub(__result.__ctz_);
                let ddn: usize = (dn as usize).min(clz_r as usize);
                m = __middle_mask_usize(clz_r.wrapping_sub(ddn as u32), __result.__ctz_);
                *__result.__seg_ &= !m;
                if __result.__ctz_ > __first.__ctz_ {
                    *__result.__seg_ |= b.wrapping_shl(__result.__ctz_.wrapping_sub(__first.__ctz_));
                } else {
                    *__result.__seg_ |= b.wrapping_shr(__first.__ctz_.wrapping_sub(__result.__ctz_));
                }
                __result.__seg_ =
                    __result.__seg_.add(ddn.wrapping_add(__result.__ctz_ as usize) / bits_per_word as usize);
                __result.__ctz_ = (ddn.wrapping_add(__result.__ctz_ as usize) % bits_per_word as usize) as u32;
                dn = (dn as usize).wrapping_sub(ddn) as isize;
                if dn > 0 {
                    m = __trailing_mask_usize((bits_per_word as isize).wrapping_sub(dn) as u32);
                    *__result.__seg_ &= !m;
                    *__result.__seg_ |= b.wrapping_shr((__first.__ctz_ as usize).wrapping_add(ddn) as u32);
                    __result.__ctz_ = dn as u32;
                }
                __first.__seg_ = __first.__seg_.add(1);
            }
            // __first.__ctz_ == 0;
            // do middle words
            let clz_r_2: u32 = (bits_per_word as u32).wrapping_sub(__result.__ctz_);
            let mut m_2 = __leading_mask_usize(__result.__ctz_);
            while n >= bits_per_word as isize {
                let b_2 = *__first.__seg_;
                *__result.__seg_ &= !m_2;
                *__result.__seg_ |= b_2.wrapping_shl(__result.__ctz_);
                __result.__seg_ = __result.__seg_.add(1);
                *__result.__seg_ &= m_2;
                *__result.__seg_ |= b_2.wrapping_shr(clz_r_2);
                n = n.wrapping_sub(bits_per_word as isize);
                __first.__seg_ = __first.__seg_.add(1);
            }
            // do last word
            if n > 0 {
                m_2 = __trailing_mask_usize((bits_per_word as isize).wrapping_sub(n) as u32);
                let b_3: usize = *__first.__seg_ & m_2;
                let dn_2 = n.min(clz_r_2 as isize) as usize;
                m_2 = __middle_mask_usize(clz_r_2.wrapping_sub(dn_2 as u32), __result.__ctz_);
                *__result.__seg_ &= !m_2;
                *__result.__seg_ |= b_3.wrapping_shl(__result.__ctz_);
                __result.__seg_ =
                    __result.__seg_.add(dn_2.wrapping_add(__result.__ctz_ as usize) / bits_per_word as usize);
                __result.__ctz_ = (dn_2.wrapping_add(__result.__ctz_ as usize) % bits_per_word as usize) as u32;
                n = (n as usize).wrapping_sub(dn_2) as isize;
                if n > 0 {
                    m_2 = __trailing_mask_usize((bits_per_word as isize).wrapping_sub(n) as u32);
                    *__result.__seg_ &= !m_2;
                    *__result.__seg_ |= b_3.wrapping_shr(dn_2 as u32);
                    __result.__ctz_ = n as u32;
                }
            }
        }
        __result
    }

    #[inline]
    pub unsafe fn call(
        __first: __bit_iterator___bitset_2_128_0,
        __last: __bit_iterator___bitset_2_128_0,
        __result: __bit_iterator___bitset_2_128_0,
    ) -> __in_out_result_2832 {
        if __first.__ctz_ == __result.__ctz_ {
            return __in_out_result_2832 { __in_: __last, __out_: Self::__aligned_impl(__first, __last, __result) };
        }
        __in_out_result_2832 { __in_: __last, __out_: Self::__unaligned_impl(__first, __last, __result) }
    }
}
