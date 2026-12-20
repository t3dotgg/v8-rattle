// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find.h

use crate::experimental::redline::copies::lib::__algorithm::find_if::{
    __find_if_8350, __find_if_c006, __find_if_const_string_ptr_9544, __find_if_string_view_ptr_d956,
};
use crate::experimental::redline::copies::lib::cwchar::__constexpr_wmemchr_u32_u32;
use crate::lib::__algorithm::find::{
    __find_generic_6c43_Lambda, __find_generic_a23b_Lambda, __find_generic_const_string_ptr_7c73_Lambda,
    __find_generic_string_view_ptr_1e0d_Lambda,
};
use crate::lib::__algorithm::unwrap_iter::{
    __Cr___rewrap_iter_T_T_75_4682f, __Cr___rewrap_iter_T_T_75_b84a3, __Cr___rewrap_iter_T_T_75_fbe6d,
    __Cr___unwrap_iter_T_62_5a597, __Cr___unwrap_iter_T_62_94129,
};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__wrap_iter, __wrap_iter_const_string_view_ptr, __wrap_iter_string_view_ptr};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};

/// generic implementation
#[inline]
pub unsafe fn __find_generic_const_string_ptr_7c73(
    __first: *const basic_string<i8>,
    __last: *const basic_string<i8>,
    __value: *const [i8; 21],
    __proj: __identity,
) -> *const basic_string<i8> {
    __find_if_const_string_ptr_9544(
        __first,
        __last,
        &mut __find_generic_const_string_ptr_7c73_Lambda { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_6c43(
    __first: *const basic_string_view<i8, char_traits_i8>,
    __last: *const basic_string_view<i8, char_traits_i8>,
    __value: *const basic_string<i8>,
    __proj: __identity,
) -> *const basic_string_view<i8, char_traits_i8> {
    __find_if_c006(__first, __last, &mut __find_generic_6c43_Lambda { __value, _of: std::marker::PhantomData }, __proj)
}

#[inline]
pub unsafe fn __find_generic_a23b(
    __first: *const basic_string_view<i8, char_traits_i8>,
    __last: *const basic_string_view<i8, char_traits_i8>,
    __value: *const basic_string_view<i8, char_traits_i8>,
    __proj: __identity,
) -> *const basic_string_view<i8, char_traits_i8> {
    __find_if_8350(__first, __last, &mut __find_generic_a23b_Lambda { __value, _of: std::marker::PhantomData }, __proj)
}

#[inline]
pub unsafe fn __find_generic_string_view_ptr_1e0d(
    __first: *mut basic_string_view<i8, char_traits_i8>,
    __last: *mut basic_string_view<i8, char_traits_i8>,
    __value: *const basic_string_view<i8, char_traits_i8>,
    __proj: __identity,
) -> *mut basic_string_view<i8, char_traits_i8> {
    __find_if_string_view_ptr_d956(
        __first,
        __last,
        &mut __find_generic_string_view_ptr_1e0d_Lambda { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

impl __find_generic_const_string_ptr_7c73_Lambda {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_55_64b3f(
        this: *const Self,
        __val: *const basic_string<i8>,
    ) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8(__val, (*this).__value as *const i8)
    }
}

impl __find_generic_6c43_Lambda {
    #[inline]
    pub unsafe fn call_string_view_ref_string_view_ref_const_55(
        this: *const Self,
        __val: basic_string_view<i8, char_traits_i8>,
    ) -> bool {
        op_eq_i8_char_traits_i8_1(__val, <basic_string<i8>>::to_string_view((*this).__value))
    }
}

#[inline]
pub unsafe fn __find_const_string_ptr_f01e(
    __first: *const basic_string<i8>,
    __last: *const basic_string<i8>,
    __value: *const [i8; 21],
    __proj: __identity,
) -> *const basic_string<i8> {
    __find_generic_const_string_ptr_7c73(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_8c1c(
    __first: *const basic_string_view<i8, char_traits_i8>,
    __last: *const basic_string_view<i8, char_traits_i8>,
    __value: *const basic_string<i8>,
    __proj: __identity,
) -> *const basic_string_view<i8, char_traits_i8> {
    __find_generic_6c43(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_1f4f(
    __first: *const basic_string_view<i8, char_traits_i8>,
    __last: *const basic_string_view<i8, char_traits_i8>,
    __value: *const basic_string_view<i8, char_traits_i8>,
    __proj: __identity,
) -> *const basic_string_view<i8, char_traits_i8> {
    __find_generic_a23b(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_string_view_ptr_f413(
    __first: *mut basic_string_view<i8, char_traits_i8>,
    __last: *mut basic_string_view<i8, char_traits_i8>,
    __value: *const basic_string_view<i8, char_traits_i8>,
    __proj: __identity,
) -> *mut basic_string_view<i8, char_traits_i8> {
    __find_generic_string_view_ptr_1e0d(__first, __last, __value, __proj)
}

/// trivially equality comparable implementations
#[inline]
pub unsafe fn __find_u32_u32___identity_0(
    __first: *mut u32,
    __last: *mut u32,
    __value: u32,
    p4: __identity,
) -> *mut u32 {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let ret_ = __constexpr_wmemchr_u32_u32(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

/// public API
#[inline]
pub unsafe fn find_const_string_view_ptr_string(
    __first: *const basic_string_view<i8, char_traits_i8>,
    __last: *const basic_string_view<i8, char_traits_i8>,
    __value: *const basic_string<i8>,
) -> *const basic_string_view<i8, char_traits_i8> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_fbe6d::<basic_string_view<i8, char_traits_i8>>(
        __first,
        __find_8c1c(
            __Cr___unwrap_iter_T_62_5a597::<*const basic_string_view<i8, char_traits_i8>>(__first),
            __Cr___unwrap_iter_T_62_5a597::<*const basic_string_view<i8, char_traits_i8>>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_d0eb(
    __first: __wrap_iter<*const basic_string<i8>>,
    __last: __wrap_iter<*const basic_string<i8>>,
    __value: *const [i8; 21],
) -> __wrap_iter<*const basic_string<i8>> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_4682f::<basic_string<i8>>(
        __first,
        __find_const_string_ptr_f01e(
            __Cr___unwrap_iter_T_62_94129::<*const basic_string<i8>>(__first),
            __Cr___unwrap_iter_T_62_94129::<*const basic_string<i8>>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_a73d(
    __first: __wrap_iter_const_string_view_ptr,
    __last: __wrap_iter_const_string_view_ptr,
    __value: *const basic_string_view<i8, char_traits_i8>,
) -> __wrap_iter_const_string_view_ptr {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_4682f::<basic_string_view<i8, char_traits_i8>>(
        __first,
        __find_1f4f(
            __Cr___unwrap_iter_T_62_94129::<*const basic_string_view<i8, char_traits_i8>>(__first),
            __Cr___unwrap_iter_T_62_94129::<*const basic_string_view<i8, char_traits_i8>>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_d83f(
    __first: __wrap_iter_string_view_ptr,
    __last: __wrap_iter_string_view_ptr,
    __value: *const basic_string_view<i8, char_traits_i8>,
) -> __wrap_iter_string_view_ptr {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_b84a3::<basic_string_view<i8, char_traits_i8>>(
        __first,
        __find_string_view_ptr_f413(
            __Cr___unwrap_iter_T_62_94129::<*mut basic_string_view<i8, char_traits_i8>>(__first),
            __Cr___unwrap_iter_T_62_94129::<*mut basic_string_view<i8, char_traits_i8>>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find___wrap_iter_u32_ptr_u32(
    __first: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    __value: u32,
) -> __wrap_iter<*mut u32> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_b84a3::<u32>(
        __first,
        __find_u32_u32___identity_0(
            __Cr___unwrap_iter_T_62_94129::<*mut u32>(__first),
            __Cr___unwrap_iter_T_62_94129::<*mut u32>(__last),
            __value,
            proj,
        ),
    )
}
