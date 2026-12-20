//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/stable_sort.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __Cr_op_sub_T_T_218_cf9af, __wrap_iter};
use crate::lib::__memory::construct_at::__Cr___construct_at_T_T_43_58845;
use crate::lib::__memory::destruct_n::__destruct_n;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_b539b, unique_ptr_TestInfo_ptr_da0a};
use crate::lib::__memory::unique_temporary_buffer::__allocate_unique_temporary_buffer;
use crate::lib::__utility::pair::pair;
use crate::test_::common::copies::lib::__algorithm::inplace_merge::__inplace_merge_5ffd;
use crate::test_::common::copies::lib::__algorithm::sort::__insertion_sort_9afe;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
use crate::third_party::googletest::src::googletest::src::gtest::TestSuite_Run_Lambda;

pub unsafe fn __insertion_sort_move_5a50(
    mut __first1: __wrap_iter<*mut *mut TestInfo>,
    __last1: __wrap_iter<*mut *mut TestInfo>,
    __first2: *mut *mut TestInfo,
    __comp: *mut TestSuite_Run_Lambda,
) {
    if !__Cr_op_eq_T_T_bc68b::<*mut TestInfo>(__first1, __last1) {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h =
            <__Cr_unique_ptr_b539b<*mut TestInfo, *mut __destruct_n>>::new_T___destruct_n_ref_170(__first2, &raw mut d);
        let _h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __Cr___construct_at_T_T_43_58845::<*mut TestInfo>(
            last2,
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*mut TestInfo>(__first1),
        );
        last2 = last2.add(1);
        while !__Cr_op_eq_T_T_bc68b::<*mut TestInfo>(
            *__wrap_iter::<*mut *mut TestInfo>::__Cr_op_inc_0be8d(&raw mut __first1),
            __last1,
        ) {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if TestSuite_Run_Lambda::call(__comp, *__first1.op_deref(), *i2) {
                __Cr___construct_at_T_T_43_58845::<*mut TestInfo>(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && TestSuite_Run_Lambda::call(__comp, *__first1.op_deref(), *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    *j2 = *i2;
                    j2 = j2.sub(1);
                }
                *j2 = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*mut TestInfo>(__first1);
            } else {
                __Cr___construct_at_T_T_43_58845::<*mut TestInfo>(
                    j2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*mut TestInfo>(__first1),
                );
            }
            last2 = last2.add(1);
        }
        <__Cr_unique_ptr_b539b<*mut TestInfo, *mut __destruct_n>>::release(&raw mut h);
    }
}

pub unsafe fn __merge_move_construct_3ad2(
    mut __first1: __wrap_iter<*mut *mut TestInfo>,
    __last1: __wrap_iter<*mut *mut TestInfo>,
    mut __first2: __wrap_iter<*mut *mut TestInfo>,
    __last2: __wrap_iter<*mut *mut TestInfo>,
    mut __result: *mut *mut TestInfo,
    __comp: *mut TestSuite_Run_Lambda,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h =
        <__Cr_unique_ptr_b539b<*mut TestInfo, *mut __destruct_n>>::new_T___destruct_n_ref_170(__result, &raw mut d);
    let _h = rt::guard(&raw mut h);
    loop {
        if __Cr_op_eq_T_T_bc68b::<*mut TestInfo>(__first1, __last1) {
            while !__Cr_op_eq_T_T_bc68b::<*mut TestInfo>(__first2, __last2) {
                __Cr___construct_at_T_T_43_58845::<*mut TestInfo>(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*mut TestInfo>(__first2),
                );
                __wrap_iter::<*mut *mut TestInfo>::__Cr_op_inc_0be8d(&raw mut __first2);
                __result = __result.add(1);
            }
            <__Cr_unique_ptr_b539b<*mut TestInfo, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if __Cr_op_eq_T_T_bc68b::<*mut TestInfo>(__first2, __last2) {
            while !__Cr_op_eq_T_T_bc68b::<*mut TestInfo>(__first1, __last1) {
                __Cr___construct_at_T_T_43_58845::<*mut TestInfo>(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*mut TestInfo>(__first1),
                );
                __wrap_iter::<*mut *mut TestInfo>::__Cr_op_inc_0be8d(&raw mut __first1);
                __result = __result.add(1);
            }
            <__Cr_unique_ptr_b539b<*mut TestInfo, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if TestSuite_Run_Lambda::call(__comp, *__first2.op_deref(), *__first1.op_deref()) {
            __Cr___construct_at_T_T_43_58845::<*mut TestInfo>(
                __result,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*mut TestInfo>(__first2),
            );
            __wrap_iter::<*mut *mut TestInfo>::__Cr_op_inc_0be8d(&raw mut __first2);
        } else {
            __Cr___construct_at_T_T_43_58845::<*mut TestInfo>(
                __result,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*mut TestInfo>(__first1),
            );
            __wrap_iter::<*mut *mut TestInfo>::__Cr_op_inc_0be8d(&raw mut __first1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign_bf88(
    mut __first1: *mut *mut TestInfo,
    __last1: *mut *mut TestInfo,
    mut __first2: *mut *mut TestInfo,
    __last2: *mut *mut TestInfo,
    mut __result: __wrap_iter<*mut *mut TestInfo>,
    __comp: *mut TestSuite_Run_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                *__result.op_deref() =
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut TestInfo>(__first1);
                __first1 = __first1.add(1);
                __wrap_iter::<*mut *mut TestInfo>::__Cr_op_inc_0be8d(&raw mut __result);
            }
            return;
        }
        if TestSuite_Run_Lambda::call(__comp, *__first2, *__first1) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut TestInfo>(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut TestInfo>(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut *mut TestInfo>::__Cr_op_inc_0be8d(&raw mut __result);
    }
    while __first2 != __last2 {
        *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut TestInfo>(__first2);
        __first2 = __first2.add(1);
        __wrap_iter::<*mut *mut TestInfo>::__Cr_op_inc_0be8d(&raw mut __result);
    }
}

pub unsafe fn __stable_sort_move_c7e3(
    __first1: __wrap_iter<*mut *mut TestInfo>,
    mut __last1: __wrap_iter<*mut *mut TestInfo>,
    __comp: *mut TestSuite_Run_Lambda,
    __len: isize,
    mut __first2: *mut *mut TestInfo,
) {
    match __len {
        0 => return,
        1 => {
            __Cr___construct_at_T_T_43_58845::<*mut TestInfo>(
                __first2,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*mut TestInfo>(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = <__Cr_unique_ptr_b539b<*mut TestInfo, *mut __destruct_n>>::new_T___destruct_n_ref_170(
                __first2, &raw mut d,
            );
            let _h2 = rt::guard(&raw mut h2);
            if TestSuite_Run_Lambda::call(
                __comp,
                *(*__wrap_iter::<*mut *mut TestInfo>::__Cr_op_dec_62b7f(&raw mut __last1)).op_deref(),
                *__first1.op_deref(),
            ) {
                __Cr___construct_at_T_T_43_58845::<*mut TestInfo>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*mut TestInfo>(__last1),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_58845::<*mut TestInfo>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*mut TestInfo>(__first1),
                );
            } else {
                __Cr___construct_at_T_T_43_58845::<*mut TestInfo>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*mut TestInfo>(__first1),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_58845::<*mut TestInfo>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*mut TestInfo>(__last1),
                );
            }
            <__Cr_unique_ptr_b539b<*mut TestInfo, *mut __destruct_n>>::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_5a50(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.__Cr_op_add_isize_const_972f5(l2);
    __stable_sort_1e32(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_1e32(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_3ad2(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_1e32(
    __first: __wrap_iter<*mut *mut TestInfo>,
    mut __last: __wrap_iter<*mut *mut TestInfo>,
    __comp: *mut TestSuite_Run_Lambda,
    __len: isize,
    __buff: *mut *mut TestInfo,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            if TestSuite_Run_Lambda::call(
                __comp,
                *(*__wrap_iter::<*mut *mut TestInfo>::__Cr_op_dec_62b7f(&raw mut __last)).op_deref(),
                *__first.op_deref(),
            ) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_0f5dd::<*mut TestInfo>(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_9afe(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.__Cr_op_add_isize_const_972f5(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(<__Cr_unique_ptr_b539b<*mut TestInfo, *mut __destruct_n>>::new_T___destruct_n_ref_170(
            __buff, &raw mut d,
        ));
        __stable_sort_move_c7e3(__first, m, __comp, l2, __buff);
        __stable_sort_move_c7e3(m, __last, __comp, __len.wrapping_sub(l2), __buff.offset(l2));
        __merge_move_assign_bf88(__buff, __buff.offset(l2), __buff.offset(l2), __buff.offset(__len), __first, __comp);
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_1e32(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_1e32(m, __last, __comp, __len.wrapping_sub(l2), __buff, __buff_size);
    __inplace_merge_5ffd(__first, m, __last, __comp, l2, __len.wrapping_sub(l2), __buff, __buff_size);
}

pub unsafe fn __stable_sort_impl_5a1b(
    __first: __wrap_iter<*mut *mut TestInfo>,
    __last: __wrap_iter<*mut *mut TestInfo>,
    __comp: *mut TestSuite_Run_Lambda,
) {
    let len = __Cr_op_sub_T_T_218_cf9af::<*mut TestInfo>(__last, __first);
    let mut unique_buf = unique_ptr_TestInfo_ptr_da0a::new();
    let _unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair::<*mut *mut TestInfo, isize>::__Cr_new_T_T_141_d5787(std::ptr::null_mut::<*mut TestInfo>(), 0);
    if len > 128 {
        unique_ptr_TestInfo_ptr_da0a::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer::<*mut TestInfo>(len)).0,
        );
        buf.first = unique_buf.__Cr_get_const_f88af();
        buf.second = (*unique_ptr_TestInfo_ptr_da0a::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_1e32(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn stable_sort_6f41(
    __first: __wrap_iter<*mut *mut TestInfo>,
    __last: __wrap_iter<*mut *mut TestInfo>,
    mut __comp: TestSuite_Run_Lambda,
) {
    __stable_sort_impl_5a1b(__first, __last, &raw mut __comp);
}
