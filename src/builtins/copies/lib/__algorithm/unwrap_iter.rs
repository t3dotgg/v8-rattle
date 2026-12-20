//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_iter.h

use crate::src::builtins::copies::lib::__memory::pointer_traits::__to_address_const_pair_const_i8_ptr_i32;
use crate::src::copies::lib::__memory::pointer_traits::__to_address_pair_const_i8_ptr_i32;
use crate::src::copies::lib::__utility::pair::pair_const_i8_ptr_i32;

// It's a contiguous iterator, so we can use a raw pointer instead
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_4ab7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_const_i8_ptr_i32_ptr_1 {
    pub _empty: u8,
}

impl __unwrap_iter_impl_pair_const_i8_ptr_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_const_i8_ptr_i32,
        __unwrapped_iter: *mut pair_const_i8_ptr_i32,
    ) -> *mut pair_const_i8_ptr_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_const_i8_ptr_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_4ab7 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const pair_const_i8_ptr_i32) -> *const pair_const_i8_ptr_i32 {
        __to_address_const_pair_const_i8_ptr_i32(__i)
    }
}

impl __unwrap_iter_impl_pair_const_i8_ptr_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_const_i8_ptr_i32) -> *mut pair_const_i8_ptr_i32 {
        __to_address_pair_const_i8_ptr_i32(__i)
    }
}

#[inline]
pub unsafe fn __unwrap_iter_6d3b(__i: *const pair_const_i8_ptr_i32) -> *const pair_const_i8_ptr_i32 {
    __unwrap_iter_impl_4ab7::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_b348(__i: *mut pair_const_i8_ptr_i32) -> *mut pair_const_i8_ptr_i32 {
    __unwrap_iter_impl_pair_const_i8_ptr_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __rewrap_iter_4470(
    __orig_iter: *mut pair_const_i8_ptr_i32,
    __iter: *mut pair_const_i8_ptr_i32,
) -> *mut pair_const_i8_ptr_i32 {
    __unwrap_iter_impl_pair_const_i8_ptr_i32_ptr_1::__rewrap(__orig_iter, __iter)
}
