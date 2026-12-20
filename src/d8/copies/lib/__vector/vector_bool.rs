//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector_bool.h

use crate::lib::__bit_reference::__bit_reference_vector_bool_1;
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_e8486;
use crate::src::copies::lib::__algorithm::fill_n::fill_n_usize_ptr_usize_usize;

impl vector_bool {
    #[inline]
    pub unsafe fn __throw_out_of_range() -> ! { __Cr___throw_out_of_range_i8_ptr_e8486(c"vector".as_ptr()) }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __n: usize) {
        (*this).__begin_ = std::ptr::null_mut::<usize>();
        (*this).__size_ = 0;
        (*this).__cap_ = 0;
        if __n > 0 {
            Self::__vallocate(this, __n);
            fill_n_usize_ptr_usize_usize((*this).__begin_, Self::__external_cap_to_internal(__n), &0);
            (*this).__size_ = __n;
        }
    }

    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> __bit_reference_vector_bool_1 {
        if __n >= Self::size(this) {
            Self::__throw_out_of_range();
        }
        Self::op_index(this, __n)
    }
}
