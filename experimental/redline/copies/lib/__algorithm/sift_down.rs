//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/sift_down.h

use crate::experimental::redline::core_::tunable::{Tunable, TunableRegistry_All_Lambda};
use crate::experimental::redline::corpus::corpus::RarityState_Entry;
use crate::experimental::redline::minimizer::minimizer::DataflowReducer_Reduce_Lambda;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__vector::vector::vector_ElementOfImplCorpusType;

#[inline]
pub unsafe fn __sift_down_238f(
    __first: *mut *const Tunable,
    __comp: *mut TunableRegistry_All_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && TunableRegistry_All_Lambda::call(__comp, *__first.offset(child), *__first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if TunableRegistry_All_Lambda::call(__comp, *__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const Tunable>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const Tunable>(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && TunableRegistry_All_Lambda::call(__comp, *__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if TunableRegistry_All_Lambda::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_b259(
    __first: *mut vector_ElementOfImplCorpusType,
    __comp: *mut DataflowReducer_Reduce_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(
            __comp,
            __first.offset(child),
            __first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(
        __comp,
        __first.offset(child),
        __first.offset(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let mut top =
        vector_ElementOfImplCorpusType::__Cr_new_T_8c437(_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
            vector_ElementOfImplCorpusType,
        >(__first.offset(__start)));
    let _top = rt::guard(&raw mut top);
    loop {
        // we are not in heap-order, swap the parent with its largest child
        vector_ElementOfImplCorpusType::__Cr_op_assign_T_3184f(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<vector_ElementOfImplCorpusType>(
                __first.offset(child),
            ),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(
                __comp,
                __first.offset(child),
                __first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, __first.offset(child), &raw const top)
        {
            break;
        }
    }
    vector_ElementOfImplCorpusType::__Cr_op_assign_T_3184f(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __floyd_sift_down_6a12(
    __first: *mut *const Tunable,
    __comp: *mut TunableRegistry_All_Lambda,
    __len: isize,
) -> *mut *const Tunable {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && TunableRegistry_All_Lambda::call(__comp, *child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const Tunable>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_00f2(
    __first: *mut vector_ElementOfImplCorpusType,
    __comp: *mut DataflowReducer_Reduce_Lambda,
    __len: isize,
) -> *mut vector_ElementOfImplCorpusType {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, child_i, child_i.add(1))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        vector_ElementOfImplCorpusType::__Cr_op_assign_T_3184f(
            hole,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<vector_ElementOfImplCorpusType>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_622c(
    __first: __wrap_iter<*mut RarityState_Entry>,
    __comp: *mut __Cr_less_755af<RarityState_Entry>,
    __len: isize,
) -> __wrap_iter<*mut RarityState_Entry> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        __wrap_iter::<*mut RarityState_Entry>::__Cr_op_add_assign_isize_e160d(&raw mut child_i, child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).call_Entry_ref(*child_i.op_deref(), *child_i.__Cr_op_add_isize_const_972f5(1).op_deref())
        {
            // right-child exists and is greater than left-child
            __wrap_iter::<*mut RarityState_Entry>::__Cr_op_inc_0be8d(&raw mut child_i);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<RarityState_Entry>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}
