//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_iter.h

use crate::src::copies::lib::__vector::vector::__Cr_vector_u16_afb8d;

// It's a contiguous iterator, so we can use a raw pointer instead
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_vector_u16_ptr_1 {
    pub _empty: u8,
}

impl __unwrap_iter_impl_vector_u16_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut __Cr_vector_u16_afb8d,
        __unwrapped_iter: *mut __Cr_vector_u16_afb8d,
    ) -> *mut __Cr_vector_u16_afb8d {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __orig_iter))
    }
}

#[inline]
pub unsafe fn __unwrap_iter_d44e(__i: *const __Cr_vector_u16_afb8d) -> *const __Cr_vector_u16_afb8d { __i }

#[inline]
pub unsafe fn __unwrap_iter_vector_u16_ptr_9cbf(__i: *mut __Cr_vector_u16_afb8d) -> *mut __Cr_vector_u16_afb8d { __i }

#[inline]
pub unsafe fn __rewrap_iter_vector_u16_ptr_e62b(
    __orig_iter: *mut __Cr_vector_u16_afb8d,
    __iter: *mut __Cr_vector_u16_afb8d,
) -> *mut __Cr_vector_u16_afb8d {
    __unwrap_iter_impl_vector_u16_ptr_1::__rewrap(__orig_iter, __iter)
}
