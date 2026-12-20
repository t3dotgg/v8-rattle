//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/push_heap.h

use crate::experimental::redline::core_::tunable::{Tunable, TunableRegistry_All_Lambda};
use crate::experimental::redline::corpus::corpus::RarityState_Entry;
use crate::experimental::redline::minimizer::minimizer::DataflowReducer_Reduce_Lambda;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__iterator::wrap_iter::{__Cr_op_sub_T_T_218_cf9af, __wrap_iter};
use crate::lib::__vector::vector::vector_ElementOfImplCorpusType;

#[inline]
pub unsafe fn __sift_up_835b(
    __first: *mut *const Tunable,
    mut __last: *mut *const Tunable,
    __comp: *mut TunableRegistry_All_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if TunableRegistry_All_Lambda::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const Tunable>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const Tunable>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !TunableRegistry_All_Lambda::call(__comp, *ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_88bf(
    __first: *mut vector_ElementOfImplCorpusType,
    mut __last: *mut vector_ElementOfImplCorpusType,
    __comp: *mut DataflowReducer_Reduce_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, ptr, {
            __last = __last.sub(1);
            __last
        }) {
            let mut t = vector_ElementOfImplCorpusType::__Cr_new_T_8c437(
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<vector_ElementOfImplCorpusType>(__last),
            );
            let ___t = rt::guard(&raw mut t);
            loop {
                vector_ElementOfImplCorpusType::__Cr_op_assign_T_3184f(
                    __last,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<vector_ElementOfImplCorpusType>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, ptr, &raw const t) {
                    break;
                }
            }
            vector_ElementOfImplCorpusType::__Cr_op_assign_T_3184f(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_77fb(
    __first: __wrap_iter<*mut RarityState_Entry>,
    mut __last: __wrap_iter<*mut RarityState_Entry>,
    __comp: *mut __Cr_less_755af<RarityState_Entry>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.__Cr_op_add_isize_const_972f5(__len);
        let p_1 = ptr.op_deref() as *const RarityState_Entry;
        let p_2 = (*__wrap_iter::<*mut RarityState_Entry>::__Cr_op_dec_62b7f(&raw mut __last)).op_deref()
            as *const RarityState_Entry;
        if (*__comp).call_Entry_ref(*p_1, *p_2) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<RarityState_Entry>(__last);
            loop {
                *__last.op_deref() =
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<RarityState_Entry>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.__Cr_op_add_isize_const_972f5(__len);
                if !(*__comp).call_Entry_ref(*ptr.op_deref(), t) {
                    break;
                }
            }
            *__last.op_deref() = t;
        }
    }
}

#[inline]
pub unsafe fn __push_heap_0b43(
    __first: __wrap_iter<*mut RarityState_Entry>,
    __last: __wrap_iter<*mut RarityState_Entry>,
    __comp: *mut __Cr_less_755af<RarityState_Entry>,
) {
    let len = __Cr_op_sub_T_T_218_cf9af::<RarityState_Entry>(__last, __first);
    __sift_up_77fb(__first, __last, __comp, len);
}

#[inline]
pub unsafe fn push_heap___wrap_iter_Entry_ptr_less_Entry(
    __first: __wrap_iter<*mut RarityState_Entry>,
    __last: __wrap_iter<*mut RarityState_Entry>,
    mut __comp: __Cr_less_755af<RarityState_Entry>,
) {
    __push_heap_0b43(__first, __last, &raw mut __comp);
}
