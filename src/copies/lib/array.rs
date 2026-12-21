// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/array

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::algorithm::lexicographical_compare_three_way;
use crate::lib::array::{array, array_0_2};
use crate::lib::compare::{SYNTH_THREE_WAY, strong_ordering};
use crate::lib::iterator::__wrap_iter;
use crate::lib::string_view::string_view;
use crate::lib::utility::{__empty, integer_sequence_9};
use crate::src::compiler::node::Node;
use crate::src::heap::cppgc_internal::free_list::FreeListEntry;
use crate::src::maglev::maglev_ir::ValueNode;
use rt::{Place as _, Ptr, Text as _};

impl array<Ptr<FreeListEntry>, 17> {
    #[inline]
    pub unsafe fn cbegin(&self) -> __wrap_iter<Ptr<Ptr<FreeListEntry>>> { self.begin() }

    #[inline]
    pub unsafe fn cend(&self) -> __wrap_iter<Ptr<Ptr<FreeListEntry>>> { self.end() }
}

#[repr(C, align(2))]
#[derive(Clone, Copy)]
pub struct Array0ExternalPointerTag {
    pub __elems: [__empty; 2],
}

impl Array0ExternalPointerTag {
    #[inline]
    pub unsafe fn data(self) -> Ptr<ExternalPointerTag> { Ptr::null() }

    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter<Ptr<u16>> { __wrap_iter::with_value(self.data()) }

    #[inline]
    pub unsafe fn end(self) -> __wrap_iter<Ptr<u16>> { __wrap_iter::with_value(self.data()) }
}

impl array_0_2<Ptr<ValueNode>> {
    /// iterators:
    #[inline]
    pub unsafe fn begin(&self) -> __wrap_iter<Ptr<Ptr<ValueNode>>> { __wrap_iter::with_value(self.data()) }

    #[inline]
    pub unsafe fn end(&self) -> __wrap_iter<Ptr<Ptr<ValueNode>>> { __wrap_iter::with_value(self.data()) }
}

impl array_0_2<Ptr<Node>> {
    /// element access:
    #[inline]
    pub unsafe fn index(&self, p1: usize) -> Ptr<Ptr<Node>> {
        __libcpp_verbose_abort(c"%s".as_ptr(), c"array:428: libc++ Hardening assertion false failed: cannot call array<T, 0>::operator[] on a zero-sized array\n".as_ptr() as *mut i8);
    }
}

#[inline]
pub unsafe fn cmp(__x: Ptr<array<usize, 4>>, __y: Ptr<array<usize, 4>>) -> strong_ordering {
    lexicographical_compare_three_way(__x.begin(), __x.end(), __y.begin(), __y.end(), SYNTH_THREE_WAY)
}

#[inline]
pub unsafe fn __to_array_rvalue_impl(
    __arr: Ptr<[string_view; 9]>,
    p2: integer_sequence_9<usize>,
) -> array<string_view, 9> {
    array::<string_view, 9> {
        __elems: [__arr[0], __arr[1], __arr[2], __arr[3], __arr[4], __arr[5], __arr[6], __arr[7], __arr[8]],
    }
}

#[inline]
pub unsafe fn to_array(__arr: Ptr<[string_view; 9]>) -> array<string_view, 9> {
    __to_array_rvalue_impl(__arr, rt::zeroed!(integer_sequence_9<usize>))
}
