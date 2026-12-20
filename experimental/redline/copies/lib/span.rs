// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/span

use crate::experimental::redline::copies::lib::__iterator::wrap_iter::__wrap_iter_const_ArgSpec_ptr;
use crate::experimental::redline::copies::lib::__vector::vector::vector_ArgSpec;
use crate::experimental::redline::core_::environment::ArgSpec;
use crate::lib::__ranges::data::data;
use crate::lib::__ranges::size::size;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_ArgSpec {
    pub __data_: *const ArgSpec,
    pub __size_: usize,
}

impl span_const_ArgSpec {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<ArgSpec>(), __size_: 0 } }

    #[inline]
    pub unsafe fn new_vector_ArgSpec_ref(__r: *mut vector_ArgSpec) -> Self {
        Self { __data_: data.call_vector_ArgSpec_ref(__r), __size_: size.call_vector_ArgSpec_ref(__r) }
    }

    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }

    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }

    #[inline]
    pub unsafe fn data(self) -> *const ArgSpec { self.__data_ }

    // [span.iter], span iterator support
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_ArgSpec_ptr { __wrap_iter_const_ArgSpec_ptr::new(self.data()) }

    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_ArgSpec_ptr {
        __wrap_iter_const_ArgSpec_ptr::new(self.data().add(self.size()))
    }
}
