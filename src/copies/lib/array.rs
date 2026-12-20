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
use crate::lib::algorithm::equal_ptr___wrap_iter;
use crate::lib::array::{
    Array0_2, ArrayStringView2, ArrayStringView3, ArrayStringView4, ArrayStringView5, ArrayStringView6,
    ArrayStringView9, array,
};
use crate::lib::iterator::__wrap_iter;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::{
    IntegerSequence0, IntegerSequence0_2, IntegerSequence0_2_4, __empty, integer_sequence_2, integer_sequence_3,
};
use crate::src::compiler::node::Node;
use crate::src::copies::lib::utility::IntegerSequenceUsize1;
use crate::src::heap::cppgc_internal::free_list::FreeListEntry;
use crate::src::maglev::maglev_ir::ValueNode;

impl array<*mut FreeListEntry, 17> {
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __wrap_iter<*const *mut FreeListEntry> { Self::begin_const(this) }

    #[inline]
    pub unsafe fn cend(this: *const Self) -> __wrap_iter<*const *mut FreeListEntry> { Self::end_const(this) }
}

#[repr(C, align(2))]
#[derive(Clone, Copy)]
pub struct ArrayExternalPointerTag {
    pub __elems: [__empty; 2],
}

impl ArrayExternalPointerTag {
    #[inline]
    pub unsafe fn data(self) -> *const ExternalPointerTag { std::ptr::null::<ExternalPointerTag>() }

    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter<*const u16> { __wrap_iter::<*const u16>::with_x(self.data()) }

    #[inline]
    pub unsafe fn end(self) -> __wrap_iter<*const u16> { __wrap_iter::<*const u16>::with_x(self.data()) }
}

impl Array0_2<*mut ValueNode> {
    /// iterators:
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut *mut ValueNode> {
        __wrap_iter::<*mut *mut ValueNode>::with_x(Self::data(this))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter<*mut *mut ValueNode> {
        __wrap_iter::<*mut *mut ValueNode>::with_x(Self::data(this))
    }
}

impl Array0_2<*mut Node> {
    /// element access:
    #[inline]
    pub unsafe fn index(this: *mut Self, p1: usize) -> *mut *mut Node {
        __libcpp_verbose_abort(c"%s".as_ptr(), c"array:428: libc++ Hardening assertion false failed: cannot call array<T, 0>::operator[] on a zero-sized array\n".as_ptr());
    }
}

#[inline]
pub unsafe fn eq(__x: *const array<*mut ValueNode, 6>, __y: *const array<*mut ValueNode, 6>) -> bool {
    equal_ptr___wrap_iter::<*mut ValueNode>(
        array::<*mut ValueNode, 6>::begin_const(__x),
        array::<*mut ValueNode, 6>::end_const(__x),
        array::<*mut ValueNode, 6>::begin_const(__y),
    )
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_2(
    __arr: *const [basic_string_view<i8, CharTraitsI8>; 2],
    p2: IntegerSequence0<usize>,
) -> ArrayStringView2 {
    ArrayStringView2 { __elems: [(*__arr)[0], (*__arr)[1]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_3(
    __arr: *const [basic_string_view<i8, CharTraitsI8>; 3],
    p2: integer_sequence_2<usize>,
) -> ArrayStringView3 {
    ArrayStringView3 { __elems: [(*__arr)[0], (*__arr)[1], (*__arr)[2]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_4(
    __arr: *const [basic_string_view<i8, CharTraitsI8>; 4],
    p2: IntegerSequence0_2<usize>,
) -> ArrayStringView4 {
    ArrayStringView4 { __elems: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_5(
    __arr: *const [basic_string_view<i8, CharTraitsI8>; 5],
    p2: integer_sequence_3<usize>,
) -> ArrayStringView5 {
    ArrayStringView5 { __elems: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3], (*__arr)[4]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_6(
    __arr: *const [basic_string_view<i8, CharTraitsI8>; 6],
    p2: IntegerSequenceUsize1,
) -> ArrayStringView6 {
    ArrayStringView6 { __elems: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3], (*__arr)[4], (*__arr)[5]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_9(
    __arr: *const [basic_string_view<i8, CharTraitsI8>; 9],
    p2: IntegerSequence0_2_4<usize>,
) -> ArrayStringView9 {
    ArrayStringView9 {
        __elems: [
            (*__arr)[0],
            (*__arr)[1],
            (*__arr)[2],
            (*__arr)[3],
            (*__arr)[4],
            (*__arr)[5],
            (*__arr)[6],
            (*__arr)[7],
            (*__arr)[8],
        ],
    }
}

#[inline]
pub unsafe fn to_array(__arr: *const [basic_string_view<i8, CharTraitsI8>; 9]) -> ArrayStringView9 {
    __to_array_rvalue_impl_9(__arr, rt::zeroed!(IntegerSequence0_2_4<usize>))
}
