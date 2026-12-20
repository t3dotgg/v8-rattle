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
use crate::lib::__memory::construct_at::__Cr___construct_at_T_T_43_39fcf;
use crate::lib::__memory::destruct_n::__destruct_n;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_b539b, unique_ptr_40bb};
use crate::lib::__utility::pair::pair;
use crate::src::torque::copies::lib::__algorithm::inplace_merge::__inplace_merge_ff36;
use crate::src::torque::copies::lib::__algorithm::sort::__insertion_sort_8fef;
use crate::src::torque::copies::lib::__memory::unique_temporary_buffer::__allocate_unique_temporary_buffer_const_ExternMacro_ptr;
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::rust_generator::NameOverloads_Lambda_1474;

pub unsafe fn __insertion_sort_move_49f1(
    mut __first1: __wrap_iter<*mut *const ExternMacro>,
    __last1: __wrap_iter<*mut *const ExternMacro>,
    __first2: *mut *const ExternMacro,
    __comp: *mut NameOverloads_Lambda_1474,
) {
    if !__Cr_op_eq_T_T_bc68b::<*const ExternMacro>(__first1, __last1) {
        let mut d: __destruct_n = __destruct_n::__Cr_new_usize_2d51b(0);
        let mut h: __Cr_unique_ptr_b539b<*const ExternMacro, *mut __destruct_n> =
            <__Cr_unique_ptr_b539b<*const ExternMacro, *mut __destruct_n>>::new_T___destruct_n_ref_170(
                __first2, &raw mut d,
            );
        let _h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __Cr___construct_at_T_T_43_39fcf::<*const ExternMacro>(
            last2,
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*const ExternMacro>(__first1),
        );
        last2 = last2.add(1);
        while !{
            let p_1 = __wrap_iter::<*mut *const ExternMacro>::__Cr_op_inc_0be8d(&raw mut __first1)
                as *const __wrap_iter<*mut *const ExternMacro>;
            __Cr_op_eq_T_T_bc68b::<*const ExternMacro>(*p_1, __last1)
        } {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if NameOverloads_Lambda_1474::call(__comp, *__first1.op_deref(), *i2) {
                __Cr___construct_at_T_T_43_39fcf::<*const ExternMacro>(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && NameOverloads_Lambda_1474::call(__comp, *__first1.op_deref(), *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    *j2 = *i2;
                    j2 = j2.sub(1);
                }
                *j2 = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*const ExternMacro>(__first1);
            } else {
                __Cr___construct_at_T_T_43_39fcf::<*const ExternMacro>(
                    j2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*const ExternMacro>(__first1),
                );
            }
            last2 = last2.add(1);
        }
        <__Cr_unique_ptr_b539b<*const ExternMacro, *mut __destruct_n>>::release(&raw mut h);
    }
}

pub unsafe fn __merge_move_construct_eb71(
    mut __first1: __wrap_iter<*mut *const ExternMacro>,
    __last1: __wrap_iter<*mut *const ExternMacro>,
    mut __first2: __wrap_iter<*mut *const ExternMacro>,
    __last2: __wrap_iter<*mut *const ExternMacro>,
    mut __result: *mut *const ExternMacro,
    __comp: *mut NameOverloads_Lambda_1474,
) {
    let mut d: __destruct_n = __destruct_n::__Cr_new_usize_2d51b(0);
    let mut h: __Cr_unique_ptr_b539b<*const ExternMacro, *mut __destruct_n> =
        <__Cr_unique_ptr_b539b<*const ExternMacro, *mut __destruct_n>>::new_T___destruct_n_ref_170(
            __result, &raw mut d,
        );
    let _h = rt::guard(&raw mut h);
    loop {
        if __Cr_op_eq_T_T_bc68b::<*const ExternMacro>(__first1, __last1) {
            while !__Cr_op_eq_T_T_bc68b::<*const ExternMacro>(__first2, __last2) {
                __Cr___construct_at_T_T_43_39fcf::<*const ExternMacro>(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*const ExternMacro>(__first2),
                );
                __wrap_iter::<*mut *const ExternMacro>::__Cr_op_inc_0be8d(&raw mut __first2);
                __result = __result.add(1);
            }
            <__Cr_unique_ptr_b539b<*const ExternMacro, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if __Cr_op_eq_T_T_bc68b::<*const ExternMacro>(__first2, __last2) {
            while !__Cr_op_eq_T_T_bc68b::<*const ExternMacro>(__first1, __last1) {
                __Cr___construct_at_T_T_43_39fcf::<*const ExternMacro>(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*const ExternMacro>(__first1),
                );
                __wrap_iter::<*mut *const ExternMacro>::__Cr_op_inc_0be8d(&raw mut __first1);
                __result = __result.add(1);
            }
            <__Cr_unique_ptr_b539b<*const ExternMacro, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if NameOverloads_Lambda_1474::call(__comp, *__first2.op_deref(), *__first1.op_deref()) {
            __Cr___construct_at_T_T_43_39fcf::<*const ExternMacro>(
                __result,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*const ExternMacro>(__first2),
            );
            __wrap_iter::<*mut *const ExternMacro>::__Cr_op_inc_0be8d(&raw mut __first2);
        } else {
            __Cr___construct_at_T_T_43_39fcf::<*const ExternMacro>(
                __result,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*const ExternMacro>(__first1),
            );
            __wrap_iter::<*mut *const ExternMacro>::__Cr_op_inc_0be8d(&raw mut __first1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign_0477(
    mut __first1: *mut *const ExternMacro,
    __last1: *mut *const ExternMacro,
    mut __first2: *mut *const ExternMacro,
    __last2: *mut *const ExternMacro,
    mut __result: __wrap_iter<*mut *const ExternMacro>,
    __comp: *mut NameOverloads_Lambda_1474,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                *__result.op_deref() =
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const ExternMacro>(__first1);
                __first1 = __first1.add(1);
                __wrap_iter::<*mut *const ExternMacro>::__Cr_op_inc_0be8d(&raw mut __result);
            }
            return;
        }
        if NameOverloads_Lambda_1474::call(__comp, *__first2, *__first1) {
            *__result.op_deref() =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const ExternMacro>(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result.op_deref() =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const ExternMacro>(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut *const ExternMacro>::__Cr_op_inc_0be8d(&raw mut __result);
    }
    while __first2 != __last2 {
        *__result.op_deref() =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const ExternMacro>(__first2);
        __first2 = __first2.add(1);
        __wrap_iter::<*mut *const ExternMacro>::__Cr_op_inc_0be8d(&raw mut __result);
    }
}

pub unsafe fn __stable_sort_move_661d(
    __first1: __wrap_iter<*mut *const ExternMacro>,
    mut __last1: __wrap_iter<*mut *const ExternMacro>,
    __comp: *mut NameOverloads_Lambda_1474,
    __len: isize,
    mut __first2: *mut *const ExternMacro,
) {
    match __len {
        0 => return,
        1 => {
            __Cr___construct_at_T_T_43_39fcf::<*const ExternMacro>(
                __first2,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*const ExternMacro>(__first1),
            );
            return;
        }
        2 => {
            let mut d: __destruct_n = __destruct_n::__Cr_new_usize_2d51b(0);
            let mut h2: __Cr_unique_ptr_b539b<*const ExternMacro, *mut __destruct_n> =
                <__Cr_unique_ptr_b539b<*const ExternMacro, *mut __destruct_n>>::new_T___destruct_n_ref_170(
                    __first2, &raw mut d,
                );
            let _h2 = rt::guard(&raw mut h2);
            if NameOverloads_Lambda_1474::call(
                __comp,
                *(*__wrap_iter::<*mut *const ExternMacro>::__Cr_op_dec_62b7f(&raw mut __last1)).op_deref(),
                *__first1.op_deref(),
            ) {
                __Cr___construct_at_T_T_43_39fcf::<*const ExternMacro>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*const ExternMacro>(__last1),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_39fcf::<*const ExternMacro>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*const ExternMacro>(__first1),
                );
            } else {
                __Cr___construct_at_T_T_43_39fcf::<*const ExternMacro>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*const ExternMacro>(__first1),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_39fcf::<*const ExternMacro>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*const ExternMacro>(__last1),
                );
            }
            <__Cr_unique_ptr_b539b<*const ExternMacro, *mut __destruct_n>>::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_49f1(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m: __wrap_iter<*mut *const ExternMacro> = __first1.__Cr_op_add_isize_const_972f5(l2);
    __stable_sort_e412(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_e412(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_eb71(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_e412(
    __first: __wrap_iter<*mut *const ExternMacro>,
    mut __last: __wrap_iter<*mut *const ExternMacro>,
    __comp: *mut NameOverloads_Lambda_1474,
    __len: isize,
    __buff: *mut *const ExternMacro,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            if NameOverloads_Lambda_1474::call(
                __comp,
                *(*__wrap_iter::<*mut *const ExternMacro>::__Cr_op_dec_62b7f(&raw mut __last)).op_deref(),
                *__first.op_deref(),
            ) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_0f5dd::<*const ExternMacro>(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_8fef(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m: __wrap_iter<*mut *const ExternMacro> = __first.__Cr_op_add_isize_const_972f5(l2);
    if __len <= __buff_size {
        let mut d: __destruct_n = __destruct_n::__Cr_new_usize_2d51b(0);
        let _h2 =
            rt::scoped(<__Cr_unique_ptr_b539b<*const ExternMacro, *mut __destruct_n>>::new_T___destruct_n_ref_170(
                __buff, &raw mut d,
            ));
        __stable_sort_move_661d(__first, m, __comp, l2, __buff);
        __stable_sort_move_661d(m, __last, __comp, __len.wrapping_sub(l2), __buff.offset(l2));
        __merge_move_assign_0477(__buff, __buff.offset(l2), __buff.offset(l2), __buff.offset(__len), __first, __comp);
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_e412(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_e412(m, __last, __comp, __len.wrapping_sub(l2), __buff, __buff_size);
    __inplace_merge_ff36(__first, m, __last, __comp, l2, __len.wrapping_sub(l2), __buff, __buff_size);
}

pub unsafe fn __stable_sort_impl_ec6c(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    __comp: *mut NameOverloads_Lambda_1474,
) {
    let len: isize = __Cr_op_sub_T_T_218_cf9af::<*const ExternMacro>(__last, __first);
    let mut unique_buf: unique_ptr_40bb = unique_ptr_40bb::new();
    let _unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf: pair<*mut *const ExternMacro, isize> =
        pair::<*mut *const ExternMacro, isize>::__Cr_new_T_T_141_d5787(std::ptr::null_mut::<*const ExternMacro>(), 0);
    if len > 128 {
        unique_ptr_40bb::op_assign_unique_ptr_40bb_ref(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer_const_ExternMacro_ptr(len)).0,
        );
        buf.first = unique_buf.__Cr_get_const_f88af();
        buf.second = (*unique_ptr_40bb::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_e412(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn stable_sort_c919(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    mut __comp: NameOverloads_Lambda_1474,
) {
    __stable_sort_impl_ec6c(__first, __last, &raw mut __comp);
}
