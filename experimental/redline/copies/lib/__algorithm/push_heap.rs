//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/push_heap.h

use crate::experimental::redline::copies::lib::__functional::operations::less_Entry;
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{__wrap_iter_Entry_ptr, op_sub_Entry_ptr};
use crate::experimental::redline::core_::tunable::{Tunable, TunableRegistry_All_Lambda};
use crate::experimental::redline::corpus::corpus::RarityState_Entry;
use crate::experimental::redline::minimizer::minimizer::DataflowReducer_Reduce_Lambda;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__vector::vector::vector_usize;

#[inline]
pub unsafe fn __sift_up_835b(
    __first: *mut *const Tunable,
    mut __last: *mut *const Tunable,
    __comp: *mut TunableRegistry_All_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut *const Tunable = __first.offset(__len);
        if TunableRegistry_All_Lambda::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_Tunable_ptr_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_Tunable_ptr_ptr_ref_0(ptr);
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
    __first: *mut vector_usize,
    mut __last: *mut vector_usize,
    __comp: *mut DataflowReducer_Reduce_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut vector_usize = __first.offset(__len);
        if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, ptr, {
            __last = __last.sub(1);
            __last
        }) {
            let mut t = vector_usize::new_vector_usize_ref(
                _IterOps__ClassicAlgPolicy::__iter_move_vector_usize_ptr_ref_0(__last),
            );
            let ___t = rt::guard(&raw mut t);
            loop {
                vector_usize::op_assign(__last, _IterOps__ClassicAlgPolicy::__iter_move_vector_usize_ptr_ref_0(ptr));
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
            vector_usize::op_assign(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_77fb(
    __first: __wrap_iter_Entry_ptr,
    mut __last: __wrap_iter_Entry_ptr,
    __comp: *mut less_Entry,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: __wrap_iter_Entry_ptr = __first.op_add(__len);
        let p_1 = ptr.op_deref() as *const RarityState_Entry;
        let p_2 = (*__wrap_iter_Entry_ptr::op_dec(&raw mut __last)).op_deref() as *const RarityState_Entry;
        if (*__comp).call(*p_1, *p_2) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_Entry_ptr_ref_0(__last);
            loop {
                *__last.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_Entry_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.op_add(__len);
                if !(*__comp).call(*ptr.op_deref(), t) {
                    break;
                }
            }
            *__last.op_deref() = t;
        }
    }
}

#[inline]
pub unsafe fn __push_heap_0b43(__first: __wrap_iter_Entry_ptr, __last: __wrap_iter_Entry_ptr, __comp: *mut less_Entry) {
    let len = op_sub_Entry_ptr(__last, __first);
    __sift_up_77fb(__first, __last, __comp, len);
}

#[inline]
pub unsafe fn push_heap___wrap_iter_Entry_ptr_less_Entry(
    __first: __wrap_iter_Entry_ptr,
    __last: __wrap_iter_Entry_ptr,
    mut __comp: less_Entry,
) {
    __push_heap_0b43(__first, __last, &raw mut __comp);
}
