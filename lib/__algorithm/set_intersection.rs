//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/set_intersection.h

use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__tree::__tree_const_iterator_usize_1501;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_BigO, vector_ElementOfImplCorpusType};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __set_intersection_result<_InIter1, _OutIter> {
    pub __in1_: _InIter1,
    pub __in2_: _InIter1,
    pub __out_: _OutIter,
}

pub type __set_intersection_result_3317 =
    __set_intersection_result<__tree_const_iterator_usize_1501, back_insert_iterator<vector_ElementOfImplCorpusType>>;

pub type __set_intersection_result_d2c9 =
    __set_intersection_result<__wrap_iter<*mut u32>, back_insert_iterator<vector_BigO>>;

impl<_InIter1: Copy, T: Copy>
    __set_intersection_result<_InIter1, back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>>
{
    /// need a constructor as C++03 aggregate init is hard
    #[inline]
    pub unsafe fn new(
        __in_iter1: _InIter1,
        __in_iter2: _InIter1,
        __out_iter: back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> Self {
        Self { __in1_: __in_iter1, __in2_: __in_iter2, __out_: __out_iter }
    }
}
