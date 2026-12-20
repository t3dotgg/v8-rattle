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

use crate::lib::__algorithm::copy::__Cr_copy_T_T_T_128_abaf9;
use crate::lib::__algorithm::in_out_result::__in_out_result;
use crate::lib::__bit_reference::{
    __Cr___specialized_algorithm_ab251, __bit_const_reference, __bit_iterator_vector_bool_0,
    __bit_iterator_vector_bool_1, __bit_reference, __leading_mask_usize, __middle_mask_usize,
    __specialized_algorithm___copy_14b5, __trailing_mask_usize, op_sub,
};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::opaque::__single_iterator;

impl __bit_iterator_vector_bool_0 {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_6aca9(self) -> __bit_reference<vector_bool> {
        __bit_reference::<vector_bool>::new(self.__seg_, 1usize.wrapping_shl(self.__ctz_))
    }

    #[inline]
    pub unsafe fn __Cr_op_inc_8690f(this: *mut Self) -> *mut Self {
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
    pub unsafe fn __Cr_op_deref_const_f50fc(self) -> bool {
        __bit_const_reference::<vector_bool>::new(self.__seg_, 1usize.wrapping_shl(self.__ctz_)).to_bool()
    }

    #[inline]
    pub unsafe fn __Cr_op_inc_31ead(this: *mut Self) -> *mut Self {
        if (*this).__ctz_ != 64 - 1 {
            (*this).__ctz_ = (*this).__ctz_.wrapping_add(1);
        } else {
            (*this).__ctz_ = 0;
            (*this).__seg_ = (*this).__seg_.add(1);
        }
        this
    }
}

impl __Cr___specialized_algorithm_ab251<__single_iterator<__bit_iterator_vector_bool_0>> {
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
            Self::__Cr___impl_T_usize_549_a0f19(__first, __n as usize);
        } else {
            Self::__Cr___impl_T_usize_549_e41d1(__first, __n as usize);
        }
        __first.__Cr_op_add_isize_const_4e7a1(__n as isize)
    }
}

impl __specialized_algorithm___copy_14b5 {
    #[inline]
    pub unsafe fn __aligned_impl(
        mut __first: __bit_iterator_vector_bool_1,
        __last: __bit_iterator_vector_bool_1,
        mut __result: __bit_iterator_vector_bool_0,
    ) -> __bit_iterator_vector_bool_0 {
        let bits_per_word: i32 = 64;
        let mut n = op_sub::<vector_bool>(__last, __first);
        if n > 0 {
            // do first word
            if __first.__ctz_ != 0 {
                let clz = (bits_per_word as u32).wrapping_sub(__first.__ctz_);
                let dn = (clz as isize).min(n);
                n = n.wrapping_sub(dn);
                let m = __middle_mask_usize(clz.wrapping_sub(dn as u32), __first.__ctz_);
                let b = *__first.__seg_ & m;
                *__result.__seg_ &= !m;
                *__result.__seg_ |= b;
                __result.__seg_ =
                    __result.__seg_.offset(dn.wrapping_add(__result.__ctz_ as isize) / bits_per_word as isize);
                __result.__ctz_ = (dn.wrapping_add(__result.__ctz_ as isize) % bits_per_word as isize) as u32;
                __first.__seg_ = __first.__seg_.add(1);
                // __first.__ctz_ = 0;
            }
            // __first.__ctz_ == 0;
            // do middle words
            let nw = (n / bits_per_word as isize) as usize;
            __Cr_copy_T_T_T_128_abaf9::<usize>(__first.__seg_, __first.__seg_.add(nw), __result.__seg_);
            n = n.wrapping_sub((nw as isize).wrapping_mul(bits_per_word as isize));
            __result.__seg_ = __result.__seg_.add(nw);
            // do last word
            if n > 0 {
                __first.__seg_ = __first.__seg_.add(nw);
                let m_2 = __trailing_mask_usize((bits_per_word as isize).wrapping_sub(n) as u32);
                let b_2 = *__first.__seg_ & m_2;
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
        let mut n = op_sub::<vector_bool>(__last, __first);
        if n > 0 {
            // do first word
            if __first.__ctz_ != 0 {
                let clz_f = (bits_per_word as u32).wrapping_sub(__first.__ctz_);
                let mut dn = (clz_f as isize).min(n);
                n = n.wrapping_sub(dn);
                let mut m = __middle_mask_usize(clz_f.wrapping_sub(dn as u32), __first.__ctz_);
                let b = *__first.__seg_ & m;
                let clz_r = (bits_per_word as u32).wrapping_sub(__result.__ctz_);
                let ddn = (dn as usize).min(clz_r as usize);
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
                dn = dn.wrapping_sub(ddn as isize);
                if dn > 0 {
                    m = __trailing_mask_usize((bits_per_word as isize).wrapping_sub(dn) as u32);
                    *__result.__seg_ &= !m;
                    *__result.__seg_ |= b.wrapping_shr((__first.__ctz_ as usize).wrapping_add(ddn) as u32);
                    __result.__ctz_ = dn as u32;
                }
                __first.__seg_ = __first.__seg_.add(1);
                // __first.__ctz_ = 0;
            }
            // __first.__ctz_ == 0;
            // do middle words
            let clz_r_2 = (bits_per_word as u32).wrapping_sub(__result.__ctz_);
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
                let b_3 = *__first.__seg_ & m_2;
                let dn_2 = n.min(clz_r_2 as isize) as usize;
                m_2 = __middle_mask_usize(clz_r_2.wrapping_sub(dn_2 as u32), __result.__ctz_);
                *__result.__seg_ &= !m_2;
                *__result.__seg_ |= b_3.wrapping_shl(__result.__ctz_);
                __result.__seg_ =
                    __result.__seg_.add(dn_2.wrapping_add(__result.__ctz_ as usize) / bits_per_word as usize);
                __result.__ctz_ = (dn_2.wrapping_add(__result.__ctz_ as usize) % bits_per_word as usize) as u32;
                n = n.wrapping_sub(dn_2 as isize);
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
    ) -> __in_out_result<__bit_iterator_vector_bool_1, __bit_iterator_vector_bool_0> {
        if __first.__ctz_ == __result.__ctz_ {
            return __in_out_result::<__bit_iterator_vector_bool_1, __bit_iterator_vector_bool_0> {
                __in_: __last,
                __out_: Self::__aligned_impl(__first, __last, __result),
            };
        }
        __in_out_result::<__bit_iterator_vector_bool_1, __bit_iterator_vector_bool_0> {
            __in_: __last,
            __out_: Self::__unaligned_impl(__first, __last, __result),
        }
    }
}
