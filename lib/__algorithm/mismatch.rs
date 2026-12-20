// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/mismatch.h

use crate::lib::__algorithm::comp::__equal_to;
use crate::lib::__algorithm::simd_utils::{
    __Cr___load_vector_u16x16_const_u16_ptr_u16_ptr_114_38e37, __all_of_i16_16, __all_of_i8_32,
    __find_first_not_set_i16_16, __find_first_not_set_i8_32, __load_vector_i8x32_const_i8_ptr,
};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::lib::__type_traits::invoke::__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2;
use crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr;
use crate::src::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_63df, __rewrap_iter_const_u16_ptr_2679, __unwrap_iter_110d, __unwrap_iter_const_u16_ptr_97a7,
};
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke___equal_to_ref_i8_ref_i8_ref___equal_to_ref_i8_ref_i8_ref_88_98e07,
    __Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae, __invoke___equal_to_ref_u16_ref_u16_ref,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_const_u16_ptr_const_u16_ptr_949bb, make_pair_const_i8_ptr_const_i8_ptr,
    make_pair_const_u16_ptr_const_u16_ptr, pair_6dbd,
};

#[inline]
pub unsafe fn __mismatch_loop_const_i8_ptr_c170(
    mut __first1: *const i8,
    __last1: *const i8,
    mut __first2: *const i8,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> pair_const_i8_ptr_const_i8_ptr {
    while __first1 != __last1 {
        if !__Cr___invoke___equal_to_ref_i8_ref_i8_ref___equal_to_ref_i8_ref_i8_ref_88_98e07(
            __pred,
            *__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2(__proj1, __first1),
            *__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2(__proj2, __first2),
        ) {
            break;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    make_pair_const_i8_ptr_const_i8_ptr(__first1, __first2)
}

#[inline]
pub unsafe fn __mismatch_loop_const_u16_ptr_c37e(
    mut __first1: *const u16,
    __last1: *const u16,
    mut __first2: *const u16,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> __Cr_pair_const_u16_ptr_const_u16_ptr_949bb {
    while __first1 != __last1 {
        if !__invoke___equal_to_ref_u16_ref_u16_ref(
            __pred,
            *__Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae(__proj1, __first1),
            *__Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae(__proj2, __first2),
        ) {
            break;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    make_pair_const_u16_ptr_const_u16_ptr(__first1, __first2)
}

#[inline]
pub unsafe fn __mismatch_vectorized_const_i8_ptr(
    mut __first1: *const i8,
    __last1: *const i8,
    mut __first2: *const i8,
) -> pair_const_i8_ptr_const_i8_ptr {
    let unroll_count: usize = 4;
    let vec_size: usize = 32;
    let orig_first1 = __first1;
    let last2: *const i8 = __first2.offset(rt::ptr_diff(__last1, __first1));
    while rt::ptr_diff(__last1, __first1) as usize >= unroll_count.wrapping_mul(vec_size) {
        {
            let mut lhs = rt::room!([rt::Vector<i8, 32>; 4]);
            let mut rhs = rt::room!([rt::Vector<i8, 32>; 4]);
            let mut i: usize = 0;
            while i != unroll_count {
                *(&raw mut lhs as *mut rt::Vector<i8, 32>).add(i) =
                    __load_vector_i8x32_const_i8_ptr(__first1.add(i.wrapping_mul(vec_size)));
                *(&raw mut rhs as *mut rt::Vector<i8, 32>).add(i) =
                    __load_vector_i8x32_const_i8_ptr(__first2.add(i.wrapping_mul(vec_size)));
                i = i.wrapping_add(1);
            }
            let mut i_2: usize = 0;
            while i_2 != unroll_count {
                {
                    let cmp_res: rt::Vector<i8, 32> = rt::vector::eq(
                        *(&raw mut lhs as *mut rt::Vector<i8, 32>).add(i_2),
                        *(&raw mut rhs as *mut rt::Vector<i8, 32>).add(i_2),
                    );
                    if !__all_of_i8_32(cmp_res) {
                        let offset: usize =
                            i_2.wrapping_mul(vec_size).wrapping_add(__find_first_not_set_i8_32(cmp_res));
                        return pair_const_i8_ptr_const_i8_ptr::__Cr_new_const_i8_ptr_const_i8_ptr_0_i8_ptr_ref_i8_ptr_ref_155_85b68(__first1.add(offset), __first2.add(offset));
                    }
                }
                i_2 = i_2.wrapping_add(1);
            }
            __first1 = __first1.add(unroll_count.wrapping_mul(vec_size));
            __first2 = __first2.add(unroll_count.wrapping_mul(vec_size));
        }
    }
    // check the remaining 0-3 vectors
    while rt::ptr_diff(__last1, __first1) as usize >= vec_size {
        {
            let cmp_res_2: rt::Vector<i8, 32> =
                rt::vector::eq(__load_vector_i8x32_const_i8_ptr(__first1), __load_vector_i8x32_const_i8_ptr(__first2));
            if !__all_of_i8_32(cmp_res_2) {
                let offset_2 = __find_first_not_set_i8_32(cmp_res_2);
                return pair_const_i8_ptr_const_i8_ptr::__Cr_new_const_i8_ptr_const_i8_ptr_0_i8_ptr_ref_i8_ptr_ref_155_85b68(__first1.add(offset_2), __first2.add(offset_2));
            }
        }
        __first1 = __first1.add(vec_size);
        __first2 = __first2.add(vec_size);
    }
    if rt::ptr_diff(__last1, __first1) == 0 {
        return pair_const_i8_ptr_const_i8_ptr::__Cr_new_i8_ptr_ref_i8_ptr_ref_0_i8_ptr_ref_i8_ptr_ref_155_ae406(
            __first1, __first2,
        );
    }
    // Check if we can load elements in front of the current pointer. If that's the case load a vector at
    // (last - vector_size) to check the remaining elements
    if rt::ptr_diff(__first1, orig_first1) as usize >= vec_size {
        __first1 = __last1.offset((vec_size as isize).wrapping_neg());
        __first2 = last2.offset((vec_size as isize).wrapping_neg());
        let offset_3 = __find_first_not_set_i8_32(rt::vector::eq(
            __load_vector_i8x32_const_i8_ptr(__first1),
            __load_vector_i8x32_const_i8_ptr(__first2),
        ));
        return pair_const_i8_ptr_const_i8_ptr::__Cr_new_const_i8_ptr_const_i8_ptr_0_i8_ptr_ref_i8_ptr_ref_155_85b68(
            __first1.add(offset_3),
            __first2.add(offset_3),
        );
    }
    let pred = rt::room!(__equal_to);
    let proj = rt::room!(__identity);
    __mismatch_loop_const_i8_ptr_c170(__first1, __last1, __first2, pred, proj, proj)
}

#[inline]
pub unsafe fn __mismatch_vectorized_const_u16_ptr(
    mut __first1: *const u16,
    __last1: *const u16,
    mut __first2: *const u16,
) -> __Cr_pair_const_u16_ptr_const_u16_ptr_949bb {
    let unroll_count: usize = 4;
    let vec_size: usize = 16;
    let orig_first1 = __first1;
    let last2: *const u16 = __first2.offset(rt::ptr_diff(__last1, __first1));
    while rt::ptr_diff(__last1, __first1) as usize >= unroll_count.wrapping_mul(vec_size) {
        {
            let mut lhs = rt::room!([rt::Vector<u16, 16>; 4]);
            let mut rhs = rt::room!([rt::Vector<u16, 16>; 4]);
            let mut i: usize = 0;
            while i != unroll_count {
                *(&raw mut lhs as *mut rt::Vector<u16, 16>).add(i) =
                    __Cr___load_vector_u16x16_const_u16_ptr_u16_ptr_114_38e37(__first1.add(i.wrapping_mul(vec_size)));
                *(&raw mut rhs as *mut rt::Vector<u16, 16>).add(i) =
                    __Cr___load_vector_u16x16_const_u16_ptr_u16_ptr_114_38e37(__first2.add(i.wrapping_mul(vec_size)));
                i = i.wrapping_add(1);
            }
            let mut i_2: usize = 0;
            while i_2 != unroll_count {
                {
                    let cmp_res: rt::Vector<i16, 16> = rt::vector::eq(
                        *(&raw mut lhs as *mut rt::Vector<u16, 16>).add(i_2),
                        *(&raw mut rhs as *mut rt::Vector<u16, 16>).add(i_2),
                    );
                    if !__all_of_i16_16(cmp_res) {
                        let offset: usize =
                            i_2.wrapping_mul(vec_size).wrapping_add(__find_first_not_set_i16_16(cmp_res));
                        return __Cr_pair_const_u16_ptr_const_u16_ptr_949bb::new_const_u16_ptr_const_u16_ptr_0(
                            __first1.add(offset),
                            __first2.add(offset),
                        );
                    }
                }
                i_2 = i_2.wrapping_add(1);
            }
            __first1 = __first1.add(unroll_count.wrapping_mul(vec_size));
            __first2 = __first2.add(unroll_count.wrapping_mul(vec_size));
        }
    }
    // check the remaining 0-3 vectors
    while rt::ptr_diff(__last1, __first1) as usize >= vec_size {
        {
            let cmp_res_2: rt::Vector<i16, 16> = rt::vector::eq(
                __Cr___load_vector_u16x16_const_u16_ptr_u16_ptr_114_38e37(__first1),
                __Cr___load_vector_u16x16_const_u16_ptr_u16_ptr_114_38e37(__first2),
            );
            if !__all_of_i16_16(cmp_res_2) {
                let offset_2 = __find_first_not_set_i16_16(cmp_res_2);
                return __Cr_pair_const_u16_ptr_const_u16_ptr_949bb::new_const_u16_ptr_const_u16_ptr_0(
                    __first1.add(offset_2),
                    __first2.add(offset_2),
                );
            }
        }
        __first1 = __first1.add(vec_size);
        __first2 = __first2.add(vec_size);
    }
    if rt::ptr_diff(__last1, __first1) == 0 {
        return __Cr_pair_const_u16_ptr_const_u16_ptr_949bb::new_u16_ptr_ref_u16_ptr_ref_0(__first1, __first2);
    }
    // Check if we can load elements in front of the current pointer. If that's the case load a vector at
    // (last - vector_size) to check the remaining elements
    if rt::ptr_diff(__first1, orig_first1) as usize >= vec_size {
        __first1 = __last1.offset((vec_size as isize).wrapping_neg());
        __first2 = last2.offset((vec_size as isize).wrapping_neg());
        let offset_3 = __find_first_not_set_i16_16(rt::vector::eq(
            __Cr___load_vector_u16x16_const_u16_ptr_u16_ptr_114_38e37(__first1),
            __Cr___load_vector_u16x16_const_u16_ptr_u16_ptr_114_38e37(__first2),
        ));
        return __Cr_pair_const_u16_ptr_const_u16_ptr_949bb::new_const_u16_ptr_const_u16_ptr_0(
            __first1.add(offset_3),
            __first2.add(offset_3),
        );
    }
    let pred = rt::room!(__equal_to);
    let proj = rt::room!(__identity);
    __mismatch_loop_const_u16_ptr_c37e(__first1, __last1, __first2, pred, proj, proj)
}

#[inline]
pub unsafe fn __mismatch_const_i8_f911(
    __first1: *const i8,
    __last1: *const i8,
    __first2: *const i8,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> pair_const_i8_ptr_const_i8_ptr {
    __mismatch_vectorized_const_i8_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __mismatch_const_u16_b1ae(
    __first1: *const u16,
    __last1: *const u16,
    __first2: *const u16,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> __Cr_pair_const_u16_ptr_const_u16_ptr_949bb {
    __mismatch_vectorized_const_u16_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __mismatch_const_i8_d021(
    __first1: *const i8,
    __last1: *const i8,
    __first2: *const i8,
    __last2: *const i8,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> pair_const_i8_ptr_const_i8_ptr {
    let len: isize = rt::ptr_diff(__last1, __first1).min(rt::ptr_diff(__last2, __first2));
    __mismatch_const_i8_f911(__first1, __first1.offset(len), __first2, __pred, __proj1, __proj2)
}

#[inline]
pub unsafe fn __mismatch_const_u16_37cd(
    __first1: *const u16,
    __last1: *const u16,
    __first2: *const u16,
    __last2: *const u16,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> __Cr_pair_const_u16_ptr_const_u16_ptr_949bb {
    let len: isize = rt::ptr_diff(__last1, __first1).min(rt::ptr_diff(__last2, __first2));
    __mismatch_const_u16_b1ae(__first1, __first1.offset(len), __first2, __pred, __proj1, __proj2)
}

#[inline]
pub unsafe fn mismatch_const_u16_ptr_e7ec(
    __first1: *const u16,
    __last1: *const u16,
    __first2: *const u16,
    __last2: *const u16,
    __pred: __equal_to,
) -> __Cr_pair_const_u16_ptr_const_u16_ptr_949bb {
    let proj = rt::room!(__identity);
    let res = __mismatch_const_u16_37cd(
        __unwrap_iter_const_u16_ptr_97a7(__first1),
        __unwrap_iter_const_u16_ptr_97a7(__last1),
        __unwrap_iter_const_u16_ptr_97a7(__first2),
        __unwrap_iter_const_u16_ptr_97a7(__last2),
        __pred,
        proj,
        proj,
    );
    __Cr_pair_const_u16_ptr_const_u16_ptr_949bb::new_const_u16_ptr_const_u16_ptr_0(
        __rewrap_iter_const_u16_ptr_2679(__first1, res.first),
        __rewrap_iter_const_u16_ptr_2679(__first2, res.second),
    )
}

#[inline]
pub unsafe fn mismatch_86d9(
    __first1: __wrap_iter_const_i8_ptr,
    __last1: __wrap_iter_const_i8_ptr,
    __first2: __wrap_iter_const_i8_ptr,
    __last2: __wrap_iter_const_i8_ptr,
    __pred: __equal_to,
) -> pair_6dbd {
    let proj = rt::room!(__identity);
    let res = __mismatch_const_i8_d021(
        __unwrap_iter_110d(__first1),
        __unwrap_iter_110d(__last1),
        __unwrap_iter_110d(__first2),
        __unwrap_iter_110d(__last2),
        __pred,
        proj,
        proj,
    );
    pair_6dbd::new_f50a(__rewrap_iter_63df(__first1, res.first), __rewrap_iter_63df(__first2, res.second))
}

#[inline]
pub unsafe fn mismatch_const_u16_ptr_const_u16_ptr(
    __first1: *const u16,
    __last1: *const u16,
    __first2: *const u16,
    __last2: *const u16,
) -> __Cr_pair_const_u16_ptr_const_u16_ptr_949bb {
    mismatch_const_u16_ptr_e7ec(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn mismatch_5ce0(
    __first1: __wrap_iter_const_i8_ptr,
    __last1: __wrap_iter_const_i8_ptr,
    __first2: __wrap_iter_const_i8_ptr,
    __last2: __wrap_iter_const_i8_ptr,
) -> pair_6dbd {
    mismatch_86d9(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}
