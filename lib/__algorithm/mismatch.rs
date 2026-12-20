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
    __all_of_i16_16, __all_of_i8_32, __find_first_not_set_i16_16, __find_first_not_set_i8_32, __load_vector,
    __load_vector_i8x32_const_i8_ptr,
};
use crate::lib::__algorithm::unwrap_iter::{
    __Cr___rewrap_iter_T_T_75_4682f, __Cr___rewrap_iter_T_T_75_fbe6d, __Cr___unwrap_iter_T_62_5a597,
    __Cr___unwrap_iter_T_62_94129,
};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__type_traits::invoke::{__invoke___equal_to_ref_i8_ref_i8_ref_88, __invoke___identity_ref};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair, pair_6dbd};
use crate::src::copies::lib::__type_traits::invoke::__invoke___equal_to_ref_u16_ref_u16_ref;

#[inline]
pub unsafe fn __mismatch_loop_const_i8_ptr_c170(
    mut __first1: *const i8,
    __last1: *const i8,
    mut __first2: *const i8,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> pair<*const i8, *const i8> {
    while __first1 != __last1 {
        if !__invoke___equal_to_ref_i8_ref_i8_ref_88(
            __pred,
            *__invoke___identity_ref::<*const i8>(__proj1, __first1),
            *__invoke___identity_ref::<*const i8>(__proj2, __first2),
        ) {
            break;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __Cr_make_pair_T_T_525_9be21::<*const i8, *const i8>(__first1, __first2)
}

#[inline]
pub unsafe fn __mismatch_loop_const_u16_ptr_c37e(
    mut __first1: *const u16,
    __last1: *const u16,
    mut __first2: *const u16,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> pair<*const u16, *const u16> {
    while __first1 != __last1 {
        if !__invoke___equal_to_ref_u16_ref_u16_ref(
            __pred,
            *__invoke___identity_ref::<*const u16>(__proj1, __first1),
            *__invoke___identity_ref::<*const u16>(__proj2, __first2),
        ) {
            break;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __Cr_make_pair_T_T_525_9be21::<*const u16, *const u16>(__first1, __first2)
}

#[inline]
pub unsafe fn __mismatch_vectorized_const_i8_ptr(
    mut __first1: *const i8,
    __last1: *const i8,
    mut __first2: *const i8,
) -> pair<*const i8, *const i8> {
    let unroll_count: usize = 4;
    let vec_size: usize = 32;
    let orig_first1 = __first1;
    let last2 = __first2.offset(rt::ptr_diff(__last1, __first1));
    while rt::ptr_diff(__last1, __first1) as usize >= 4 * 32 {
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
                        let offset = i_2.wrapping_mul(vec_size).wrapping_add(__find_first_not_set_i8_32(cmp_res));
                        return pair::<*const i8, *const i8>::__Cr_new_T_T_155_a811d(
                            __first1.add(offset),
                            __first2.add(offset),
                        );
                    }
                }
                i_2 = i_2.wrapping_add(1);
            }
            __first1 = __first1.add(4 * 32);
            __first2 = __first2.add(4 * 32);
        }
    }
    // check the remaining 0-3 vectors
    while rt::ptr_diff(__last1, __first1) as usize >= vec_size {
        {
            let cmp_res_2: rt::Vector<i8, 32> =
                rt::vector::eq(__load_vector_i8x32_const_i8_ptr(__first1), __load_vector_i8x32_const_i8_ptr(__first2));
            if !__all_of_i8_32(cmp_res_2) {
                let offset_2 = __find_first_not_set_i8_32(cmp_res_2);
                return pair::<*const i8, *const i8>::__Cr_new_T_T_155_a811d(
                    __first1.add(offset_2),
                    __first2.add(offset_2),
                );
            }
        }
        __first1 = __first1.add(vec_size);
        __first2 = __first2.add(vec_size);
    }
    if rt::ptr_diff(__last1, __first1) == 0 {
        return pair::<*const i8, *const i8>::__Cr_new_T_T_155_a811d(__first1, __first2);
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
        return pair::<*const i8, *const i8>::__Cr_new_T_T_155_a811d(__first1.add(offset_3), __first2.add(offset_3));
    } // else loop over the elements individually
    let pred = rt::room!(__equal_to);
    let proj = rt::room!(__identity);
    __mismatch_loop_const_i8_ptr_c170(__first1, __last1, __first2, pred, proj, proj)
}

#[inline]
pub unsafe fn __mismatch_vectorized_const_u16_ptr(
    mut __first1: *const u16,
    __last1: *const u16,
    mut __first2: *const u16,
) -> pair<*const u16, *const u16> {
    let unroll_count: usize = 4;
    let vec_size: usize = 16;
    let orig_first1 = __first1;
    let last2 = __first2.offset(rt::ptr_diff(__last1, __first1));
    while rt::ptr_diff(__last1, __first1) as usize >= 4 * 16 {
        {
            let mut lhs = rt::room!([rt::Vector<u16, 16>; 4]);
            let mut rhs = rt::room!([rt::Vector<u16, 16>; 4]);
            let mut i: usize = 0;
            while i != unroll_count {
                *(&raw mut lhs as *mut rt::Vector<u16, 16>).add(i) =
                    __load_vector(__first1.add(i.wrapping_mul(vec_size)));
                *(&raw mut rhs as *mut rt::Vector<u16, 16>).add(i) =
                    __load_vector(__first2.add(i.wrapping_mul(vec_size)));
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
                        let offset = i_2.wrapping_mul(vec_size).wrapping_add(__find_first_not_set_i16_16(cmp_res));
                        return pair::<*const u16, *const u16>::__Cr_new_T_T_155_a811d(
                            __first1.add(offset),
                            __first2.add(offset),
                        );
                    }
                }
                i_2 = i_2.wrapping_add(1);
            }
            __first1 = __first1.add(4 * 16);
            __first2 = __first2.add(4 * 16);
        }
    }
    // check the remaining 0-3 vectors
    while rt::ptr_diff(__last1, __first1) as usize >= vec_size {
        {
            let cmp_res_2: rt::Vector<i16, 16> = rt::vector::eq(__load_vector(__first1), __load_vector(__first2));
            if !__all_of_i16_16(cmp_res_2) {
                let offset_2 = __find_first_not_set_i16_16(cmp_res_2);
                return pair::<*const u16, *const u16>::__Cr_new_T_T_155_a811d(
                    __first1.add(offset_2),
                    __first2.add(offset_2),
                );
            }
        }
        __first1 = __first1.add(vec_size);
        __first2 = __first2.add(vec_size);
    }
    if rt::ptr_diff(__last1, __first1) == 0 {
        return pair::<*const u16, *const u16>::__Cr_new_T_T_155_a811d(__first1, __first2);
    }
    // Check if we can load elements in front of the current pointer. If that's the case load a vector at
    // (last - vector_size) to check the remaining elements
    if rt::ptr_diff(__first1, orig_first1) as usize >= vec_size {
        __first1 = __last1.offset((vec_size as isize).wrapping_neg());
        __first2 = last2.offset((vec_size as isize).wrapping_neg());
        let offset_3 = __find_first_not_set_i16_16(rt::vector::eq(__load_vector(__first1), __load_vector(__first2)));
        return pair::<*const u16, *const u16>::__Cr_new_T_T_155_a811d(__first1.add(offset_3), __first2.add(offset_3));
    } // else loop over the elements individually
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
) -> pair<*const i8, *const i8> {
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
) -> pair<*const u16, *const u16> {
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
) -> pair<*const i8, *const i8> {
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
) -> pair<*const u16, *const u16> {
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
) -> pair<*const u16, *const u16> {
    let proj = rt::room!(__identity);
    let res = __mismatch_const_u16_37cd(
        __Cr___unwrap_iter_T_62_5a597::<*const u16>(__first1),
        __Cr___unwrap_iter_T_62_5a597::<*const u16>(__last1),
        __Cr___unwrap_iter_T_62_5a597::<*const u16>(__first2),
        __Cr___unwrap_iter_T_62_5a597::<*const u16>(__last2),
        __pred,
        proj,
        proj,
    );
    pair::<*const u16, *const u16>::__Cr_new_T_T_155_a811d(
        __Cr___rewrap_iter_T_T_75_fbe6d::<u16>(__first1, res.first),
        __Cr___rewrap_iter_T_T_75_fbe6d::<u16>(__first2, res.second),
    )
}

#[inline]
pub unsafe fn mismatch_86d9(
    __first1: __wrap_iter<*const i8>,
    __last1: __wrap_iter<*const i8>,
    __first2: __wrap_iter<*const i8>,
    __last2: __wrap_iter<*const i8>,
    __pred: __equal_to,
) -> pair_6dbd {
    let proj = rt::room!(__identity);
    let res = __mismatch_const_i8_d021(
        __Cr___unwrap_iter_T_62_94129::<*const i8>(__first1),
        __Cr___unwrap_iter_T_62_94129::<*const i8>(__last1),
        __Cr___unwrap_iter_T_62_94129::<*const i8>(__first2),
        __Cr___unwrap_iter_T_62_94129::<*const i8>(__last2),
        __pred,
        proj,
        proj,
    );
    pair_6dbd::__Cr_new_T_T_155_a811d(
        __Cr___rewrap_iter_T_T_75_4682f::<i8>(__first1, res.first),
        __Cr___rewrap_iter_T_T_75_4682f::<i8>(__first2, res.second),
    )
}

#[inline]
pub unsafe fn mismatch_const_u16_ptr_const_u16_ptr(
    __first1: *const u16,
    __last1: *const u16,
    __first2: *const u16,
    __last2: *const u16,
) -> pair<*const u16, *const u16> {
    mismatch_const_u16_ptr_e7ec(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn mismatch_5ce0(
    __first1: __wrap_iter<*const i8>,
    __last1: __wrap_iter<*const i8>,
    __first2: __wrap_iter<*const i8>,
    __last2: __wrap_iter<*const i8>,
) -> pair_6dbd {
    mismatch_86d9(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}
