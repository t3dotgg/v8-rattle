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

use crate::lib::__bit_reference::{
    __bit_const_reference_vector_bool, __bit_iterator_vector_bool_0, __bit_reference_vector_bool_1,
    __leading_mask_usize, __middle_mask_usize, __specialized_algorithm___fill_n_105e, __trailing_mask_usize,
};
use crate::lib::__memory::pointer_traits::__to_address_usize;
use crate::src::copies::lib::__algorithm::copy::copy_const_usize_ptr_usize_ptr;
use crate::src::copies::lib::__memory::pointer_traits::__to_address_const_usize;
use crate::test_::unittests::copies::lib::__algorithm::in_out_result::__in_out_result_9b43;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bit_reference___bitset_256_16383_1 {
    pub __seg_: *mut usize,
    pub __mask_: usize,
}

impl __bit_reference___bitset_256_16383_1 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __x: bool) -> *mut Self {
        if __x {
            *(*this).__seg_ |= (*this).__mask_;
        } else {
            *(*this).__seg_ &= !(*this).__mask_;
        }
        this
    }

    #[inline]
    pub unsafe fn new(__s: *mut usize, __m: usize) -> Self { Self { __seg_: __s, __mask_: __m } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bit_const_reference___bitset_256_16383 {
    pub __seg_: *const usize,
    pub __mask_: usize,
}

impl __bit_const_reference___bitset_256_16383 {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { (*self.__seg_ & self.__mask_) != 0 }

    #[inline]
    pub unsafe fn new(__s: *const usize, __m: usize) -> Self { Self { __seg_: __s, __mask_: __m } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bit_iterator_vector_bool_1 {
    pub __seg_: *const usize,
    pub __ctz_: u32,
}

impl __bit_iterator_vector_bool_0 {
    #[inline]
    pub unsafe fn op_deref(self) -> __bit_reference_vector_bool_1 {
        __bit_reference_vector_bool_1::new(self.__seg_, 1usize.wrapping_shl(self.__ctz_))
    }
}

impl __bit_iterator_vector_bool_1 {
    #[inline]
    pub unsafe fn op_deref(self) -> bool {
        __bit_const_reference_vector_bool::new(self.__seg_, 1usize.wrapping_shl(self.__ctz_)).to_bool()
    }
}

impl __bit_iterator_vector_bool_0 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).__ctz_ != 64 - 1 {
            (*this).__ctz_ = (*this).__ctz_.wrapping_add(1);
        } else {
            (*this).__ctz_ = 0;
            (*this).__seg_ = (*this).__seg_.add(1);
        }
        this
    }
}

impl __bit_iterator_vector_bool_1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).__ctz_ != 64 - 1 {
            (*this).__ctz_ = (*this).__ctz_.wrapping_add(1);
        } else {
            (*this).__ctz_ = 0;
            (*this).__seg_ = (*this).__seg_.add(1);
        }
        this
    }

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

    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut t = self;
        Self::op_add_assign(&raw mut t, __n);
        t
    }
}

#[inline]
pub unsafe fn op_sub(__x: __bit_iterator_vector_bool_1, __y: __bit_iterator_vector_bool_1) -> isize {
    rt::ptr_diff(__x.__seg_, __y.__seg_)
        .wrapping_mul(64)
        .wrapping_add(__x.__ctz_ as isize)
        .wrapping_sub(__y.__ctz_ as isize)
}

#[inline]
pub unsafe fn op_eq(__x: __bit_iterator_vector_bool_1, __y: __bit_iterator_vector_bool_1) -> bool {
    __x.__seg_ == __y.__seg_ && __x.__ctz_ == __y.__ctz_
}

impl __bit_iterator_vector_bool_1 {
    #[inline]
    pub unsafe fn new(__s: *const usize, __ctz: u32) -> Self { Self { __seg_: __s, __ctz_: __ctz } }
}

impl __specialized_algorithm___fill_n_105e {
    #[inline]
    pub unsafe fn call_u32_i32(
        __first: __bit_iterator_vector_bool_0,
        __n: u32,
        __value: *const i32,
    ) -> __bit_iterator_vector_bool_0 {
        if __n <= 0 {
            return __first;
        }
        if *__value != 0 {
            Self::__impl_1(__first, __n as usize);
        } else {
            Self::__impl_0(__first, __n as usize);
        }
        __first.op_add(__n as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __specialized_algorithm___copy_14b5 {
    pub _empty: u8,
}

impl __specialized_algorithm___copy_14b5 {
    #[inline]
    pub unsafe fn __aligned_impl(
        mut __first: __bit_iterator_vector_bool_1,
        __last: __bit_iterator_vector_bool_1,
        mut __result: __bit_iterator_vector_bool_0,
    ) -> __bit_iterator_vector_bool_0 {
        let bits_per_word: i32 = 64;
        let mut n = op_sub(__last, __first);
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
            copy_const_usize_ptr_usize_ptr(
                __to_address_const_usize(__first.__seg_),
                __to_address_const_usize(__first.__seg_.add(nw)),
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
        mut __first: __bit_iterator_vector_bool_1,
        __last: __bit_iterator_vector_bool_1,
        mut __result: __bit_iterator_vector_bool_0,
    ) -> __bit_iterator_vector_bool_0 {
        let bits_per_word: i32 = 64;
        let mut n = op_sub(__last, __first);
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
        __first: __bit_iterator_vector_bool_1,
        __last: __bit_iterator_vector_bool_1,
        __result: __bit_iterator_vector_bool_0,
    ) -> __in_out_result_9b43 {
        if __first.__ctz_ == __result.__ctz_ {
            return __in_out_result_9b43 { __in_: __last, __out_: Self::__aligned_impl(__first, __last, __result) };
        }
        __in_out_result_9b43 { __in_: __last, __out_: Self::__unaligned_impl(__first, __last, __result) }
    }
}
