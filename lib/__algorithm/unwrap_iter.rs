//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_iter.h

use crate::lib::__hash_table::__hash_const_iterator___hash_node_usize_void_ptr_ptr;
use crate::lib::__iterator::ostreambuf_iterator::ostreambuf_iterator_i8;
use crate::lib::__memory::pointer_traits::{
    __Cr___to_address_const_i8_i8_ptr_141_4d832, __Cr___to_address_const_i8_i8_ptr_141_8dbbd, __to_address_i8,
    __to_address_usize,
};

// Default case - we can't unwrap anything
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_4d4a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ostreambuf_iterator_i8_0 {
    pub _empty: u8,
}

impl __unwrap_iter_impl_ostreambuf_iterator_i8_0 {
    #[inline]
    pub unsafe fn __Cr___rewrap_ostreambuf_iterator_i8_ostreambuf_iterator_i8_d262a(
        p1: ostreambuf_iterator_i8,
        __iter: ostreambuf_iterator_i8,
    ) -> ostreambuf_iterator_i8 {
        __iter
    }

    #[inline]
    pub unsafe fn __Cr___rewrap_ostreambuf_iterator_i8_ostreambuf_iterator_i8_da410(
        p1: ostreambuf_iterator_i8,
        __iter: ostreambuf_iterator_i8,
    ) -> ostreambuf_iterator_i8 {
        __iter
    }
}

impl __unwrap_iter_impl_4d4a {
    #[inline]
    pub unsafe fn __unwrap(
        __i: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
    ) -> __hash_const_iterator___hash_node_usize_void_ptr_ptr {
        __i
    }
}

impl __unwrap_iter_impl_ostreambuf_iterator_i8_0 {
    #[inline]
    pub unsafe fn __Cr___unwrap_ostreambuf_iterator_i8_58fdd(__i: ostreambuf_iterator_i8) -> ostreambuf_iterator_i8 {
        __i
    }

    #[inline]
    pub unsafe fn __Cr___unwrap_ostreambuf_iterator_i8_a8517(__i: ostreambuf_iterator_i8) -> ostreambuf_iterator_i8 {
        __i
    }
}

// It's a contiguous iterator, so we can use a raw pointer instead
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_i8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_i8_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_i8_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_pair_string_string_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_string_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_const_string_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_string_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_string_string_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_string_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_string_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_usize_ptr_1 {
    pub _empty: u8,
}

impl __unwrap_iter_impl_i8_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___rewrap_i8_ptr_i8_ptr_64dbf(__orig_iter: *mut i8, __unwrapped_iter: *mut i8) -> *mut i8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_i8(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_i8_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___rewrap_i8_ptr_i8_ptr_64d9b(__orig_iter: *const i8, __unwrapped_iter: *const i8) -> *const i8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_const_i8_i8_ptr_141_4d832(__orig_iter)))
    }

    #[inline]
    pub unsafe fn __Cr___rewrap_i8_ptr_i8_ptr_0966e(__orig_iter: *const i8, __unwrapped_iter: *const i8) -> *const i8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __Cr___to_address_const_i8_i8_ptr_141_8dbbd(__orig_iter)))
    }
}

impl __unwrap_iter_impl_usize_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut usize, __unwrapped_iter: *mut usize) -> *mut usize {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_usize(__orig_iter)))
    }
}

impl __unwrap_iter_impl_i8_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap_i8_ptr_931b5(__i: *mut i8) -> *mut i8 { __to_address_i8(__i) }
}

impl __unwrap_iter_impl_const_i8_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap_i8_ptr_70d6b(__i: *const i8) -> *const i8 {
        __Cr___to_address_const_i8_i8_ptr_141_4d832(__i)
    }

    #[inline]
    pub unsafe fn __Cr___unwrap_i8_ptr_fd8a9(__i: *const i8) -> *const i8 {
        __Cr___to_address_const_i8_i8_ptr_141_8dbbd(__i)
    }
}

impl __unwrap_iter_impl_usize_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut usize) -> *mut usize { __to_address_usize(__i) }
}

#[inline]
pub unsafe fn __unwrap_iter_i8_ptr_e0e1(__i: *mut i8) -> *mut i8 {
    __unwrap_iter_impl_i8_ptr_1::__Cr___unwrap_i8_ptr_931b5(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_i8_ptr_e0fc(__i: *const i8) -> *const i8 {
    __unwrap_iter_impl_const_i8_ptr_1::__Cr___unwrap_i8_ptr_70d6b(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_i8_ptr_cc25(__i: *const i8) -> *const i8 {
    __unwrap_iter_impl_const_i8_ptr_1::__Cr___unwrap_i8_ptr_fd8a9(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d85f(
    __i: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
) -> __hash_const_iterator___hash_node_usize_void_ptr_ptr {
    __unwrap_iter_impl_4d4a::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4254(__i: ostreambuf_iterator_i8) -> ostreambuf_iterator_i8 {
    __unwrap_iter_impl_ostreambuf_iterator_i8_0::__Cr___unwrap_ostreambuf_iterator_i8_58fdd(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5f42(__i: ostreambuf_iterator_i8) -> ostreambuf_iterator_i8 {
    __unwrap_iter_impl_ostreambuf_iterator_i8_0::__Cr___unwrap_ostreambuf_iterator_i8_a8517(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_usize_ptr_4586(__i: *mut usize) -> *mut usize {
    __unwrap_iter_impl_usize_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __rewrap_iter_i8_ptr_i8_ptr_3380(__orig_iter: *mut i8, __iter: *mut i8) -> *mut i8 {
    __unwrap_iter_impl_i8_ptr_1::__Cr___rewrap_i8_ptr_i8_ptr_64dbf(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_i8_ptr_cfce(__orig_iter: *const i8, __iter: *const i8) -> *const i8 {
    __unwrap_iter_impl_const_i8_ptr_1::__Cr___rewrap_i8_ptr_i8_ptr_64d9b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_i8_ptr_0f4a(__orig_iter: *const i8, __iter: *const i8) -> *const i8 {
    __unwrap_iter_impl_const_i8_ptr_1::__Cr___rewrap_i8_ptr_i8_ptr_0966e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5403(
    __orig_iter: ostreambuf_iterator_i8,
    __iter: ostreambuf_iterator_i8,
) -> ostreambuf_iterator_i8 {
    __unwrap_iter_impl_ostreambuf_iterator_i8_0::__Cr___rewrap_ostreambuf_iterator_i8_ostreambuf_iterator_i8_d262a(
        __orig_iter,
        __iter,
    )
}

#[inline]
pub unsafe fn __rewrap_iter_4b9a(
    __orig_iter: ostreambuf_iterator_i8,
    __iter: ostreambuf_iterator_i8,
) -> ostreambuf_iterator_i8 {
    __unwrap_iter_impl_ostreambuf_iterator_i8_0::__Cr___rewrap_ostreambuf_iterator_i8_ostreambuf_iterator_i8_da410(
        __orig_iter,
        __iter,
    )
}

#[inline]
pub unsafe fn __rewrap_iter_usize_ptr_52c7(__orig_iter: *mut usize, __iter: *mut usize) -> *mut usize {
    __unwrap_iter_impl_usize_ptr_1::__rewrap(__orig_iter, __iter)
}
