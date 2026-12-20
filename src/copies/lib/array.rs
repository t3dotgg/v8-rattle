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

use std::ptr;
use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::array::{array, array_0_2};
use crate::lib::iterator::__wrap_iter;
use crate::lib::string_view::string_view;
use crate::lib::utility::{
    __empty, integer_sequence, integer_sequence_2, integer_sequence_4, integer_sequence_5, integer_sequence_9,
};
use crate::src::compiler::node::Node;
use crate::src::copies::lib::utility::integer_sequence_6;
use crate::src::heap::cppgc_internal::free_list::FreeListEntry;
use crate::src::maglev::maglev_ir::ValueNode;

impl array<i8, 256> {
    /// iterators:
    #[inline]
    pub unsafe fn begin_mut_i8(this: *mut Self) -> __wrap_iter<*mut i8> {
        __wrap_iter::with_value(Self::data_mut_i8(this))
    }

    #[inline]
    pub unsafe fn data_mut_i8(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems as *mut i8 }
}

impl array<u8, 16> {
    #[inline]
    pub unsafe fn begin_mut_u8(this: *mut Self) -> __wrap_iter<*mut u8> {
        __wrap_iter::with_value(Self::data_mut_u8(this))
    }

    #[inline]
    pub unsafe fn end_mut_u8(this: *mut Self) -> __wrap_iter<*mut u8> {
        __wrap_iter::with_value(Self::data_mut_u8(this).add(16))
    }

    #[inline]
    pub unsafe fn data_mut_u8(this: *mut Self) -> *mut u8 { &raw mut (*this).__elems as *mut u8 }
}

impl array<*mut FreeListEntry, 17> {
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __wrap_iter<*const *mut FreeListEntry> { Self::begin(this) }

    #[inline]
    pub unsafe fn cend(this: *const Self) -> __wrap_iter<*const *mut FreeListEntry> { Self::end(this) }
}

#[repr(C, align(2))]
#[derive(Clone, Copy)]
pub struct Array0ExternalPointerTag {
    pub __elems: [__empty; 2],
}

impl Array0ExternalPointerTag {
    #[inline]
    pub unsafe fn data(self) -> *const ExternalPointerTag { ptr::null() }

    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter<*const u16> { __wrap_iter::with_value(self.data()) }

    #[inline]
    pub unsafe fn end(self) -> __wrap_iter<*const u16> { __wrap_iter::with_value(self.data()) }
}

impl array_0_2<*mut ValueNode> {
    /// iterators:
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut *mut ValueNode> {
        __wrap_iter::with_value(Self::data(this))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter<*mut *mut ValueNode> { __wrap_iter::with_value(Self::data(this)) }
}

impl array_0_2<*mut Node> {
    /// element access:
    #[inline]
    pub unsafe fn index(this: *mut Self, p1: usize) -> *mut *mut Node {
        __libcpp_verbose_abort(c"%s".as_ptr(), c"array:428: libc++ Hardening assertion false failed: cannot call array<T, 0>::operator[] on a zero-sized array\n".as_ptr());
    }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_2(
    __arr: *const [string_view; 2],
    p2: integer_sequence_2<usize>,
) -> array<string_view, 2> {
    array::<string_view, 2> { __elems: [(*__arr)[0], (*__arr)[1]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_3(
    __arr: *const [string_view; 3],
    p2: integer_sequence<usize>,
) -> array<string_view, 3> {
    array::<string_view, 3> { __elems: [(*__arr)[0], (*__arr)[1], (*__arr)[2]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_4(
    __arr: *const [string_view; 4],
    p2: integer_sequence_4<usize>,
) -> array<string_view, 4> {
    array::<string_view, 4> { __elems: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_5(
    __arr: *const [string_view; 5],
    p2: integer_sequence_5<usize>,
) -> array<string_view, 5> {
    array::<string_view, 5> { __elems: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3], (*__arr)[4]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_6(
    __arr: *const [string_view; 6],
    p2: integer_sequence_6,
) -> array<string_view, 6> {
    array::<string_view, 6> { __elems: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3], (*__arr)[4], (*__arr)[5]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_9(
    __arr: *const [string_view; 9],
    p2: integer_sequence_9<usize>,
) -> array<string_view, 9> {
    array::<string_view, 9> {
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
pub unsafe fn to_array(__arr: *const [string_view; 9]) -> array<string_view, 9> {
    __to_array_rvalue_impl_9(__arr, rt::zeroed!(integer_sequence_9<usize>))
}
