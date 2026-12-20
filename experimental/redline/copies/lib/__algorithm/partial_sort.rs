//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/partial_sort.h

use crate::experimental::redline::copies::lib::__algorithm::make_heap::{__make_heap_96b9, __make_heap_d8d8};
use crate::experimental::redline::copies::lib::__algorithm::sift_down::{__sift_down_238f, __sift_down_b259};
use crate::experimental::redline::copies::lib::__algorithm::sort_heap::{__sort_heap_5ec1, __sort_heap_d793};
use crate::experimental::redline::core_::tunable::{Tunable, TunableRegistry_All_Lambda};
use crate::experimental::redline::minimizer::minimizer::DataflowReducer_Reduce_Lambda;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__vector::vector::vector_ElementOfImplCorpusType;

#[inline]
pub unsafe fn __partial_sort_impl_f3d1(
    __first: *mut *const Tunable,
    __middle: *mut *const Tunable,
    __last: *mut *const Tunable,
    __comp: *mut TunableRegistry_All_Lambda,
) -> *mut *const Tunable {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *const Tunable>(__middle, __last);
    }
    __make_heap_d8d8(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if TunableRegistry_All_Lambda::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*const Tunable>(i, __first);
            __sift_down_238f(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_d793(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_b61b(
    __first: *mut vector_ElementOfImplCorpusType,
    __middle: *mut vector_ElementOfImplCorpusType,
    __last: *mut vector_ElementOfImplCorpusType,
    __comp: *mut DataflowReducer_Reduce_Lambda,
) -> *mut vector_ElementOfImplCorpusType {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut vector_ElementOfImplCorpusType>(__middle, __last);
    }
    __make_heap_96b9(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if DataflowReducer_Reduce_Lambda::call_vector_usize_vector_usize(__comp, i, __first) {
            _IterOps__ClassicAlgPolicy::iter_swap_vector_usize_ptr_ref(i, __first);
            __sift_down_b259(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_5ec1(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_05d7(
    __first: *mut *const Tunable,
    __middle: *mut *const Tunable,
    __last: *mut *const Tunable,
    __comp: *mut TunableRegistry_All_Lambda,
) -> *mut *const Tunable {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *const Tunable>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_f3d1(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_c970(
    __first: *mut vector_ElementOfImplCorpusType,
    __middle: *mut vector_ElementOfImplCorpusType,
    __last: *mut vector_ElementOfImplCorpusType,
    __comp: *mut DataflowReducer_Reduce_Lambda,
) -> *mut vector_ElementOfImplCorpusType {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut vector_ElementOfImplCorpusType>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_b61b(__first, __middle, __last, __comp);
    last_iter
}
