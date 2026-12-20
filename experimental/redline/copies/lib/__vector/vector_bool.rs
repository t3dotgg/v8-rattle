//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector_bool.h

use crate::lib::__algorithm::fill_n::fill_n_T_usize_bool_ref_67;
use crate::lib::__bit_reference::__bit_iterator_vector_bool_0;
use crate::lib::__vector::vector_bool::vector_bool;

impl vector_bool {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __bit_iterator_vector_bool_0 { Self::__make_iter(this, 0) }

    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).__size_ = 0; }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __n: usize, __x: *const bool) {
        (*this).__size_ = 0;
        if __n > 0 {
            let c = Self::capacity(this);
            if __n <= c {
                (*this).__size_ = __n;
            } else {
                let mut v = Self::new_allocator_bool_ref(Self::get_allocator(this));
                let ___v = rt::guard(&raw mut v);
                Self::reserve(&raw mut v, Self::__recommend(this, __n));
                v.__size_ = __n;
                Self::swap(this, &raw mut v);
            }
            fill_n_T_usize_bool_ref_67::<Self>(Self::begin(this), __n, __x);
        }
    }
}
