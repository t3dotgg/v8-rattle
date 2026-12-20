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
    __find_if_52bc, __find_if_8350, __find_if_bfab, __find_if_c006, __find_if_const_string_ptr_9544,
    __find_if_string_ptr_1950, __find_if_string_ptr_395c, __find_if_string_ptr_64ec, __find_if_string_ptr_6a54,
    __find_if_string_ptr_6c20, __find_if_string_ptr_833f, __find_if_string_ptr_8cb6, __find_if_string_ptr_bffb,
    __find_if_string_view_ptr_d956,
};
use crate::experimental::redline::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_2570, __rewrap_iter_38a5, __rewrap_iter_3b1c, __rewrap_iter_b177, __rewrap_iter_d5dc,
    __rewrap_iter_dc61, __unwrap_iter_5bfc, __unwrap_iter_6ff0, __unwrap_iter_7938, __unwrap_iter_ed84,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Generator_ptr_ptr, __wrap_iter_Identifier_ptr_ptr,
};
use crate::experimental::redline::copies::lib::cwchar::__constexpr_wmemchr_u32_u32;
use crate::experimental::redline::fast::ast::Identifier;
use crate::experimental::redline::generators::generator::Generator;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_string_ptr, __wrap_iter_string_ptr};
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, string};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::src::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_a1d4, __rewrap_iter_ed81, __unwrap_iter_43e6, __unwrap_iter_5fb6, __unwrap_iter_7b97,
    __unwrap_iter_bcc3,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_string_view_ptr, __wrap_iter_string_view_ptr, __wrap_iter_u32_ptr,
};

// generic implementation
#[inline]
pub unsafe fn __find_generic_const_string_ptr_7c73(
    __first: *const string,
    __last: *const string,
    __value: *const [i8; 21],
    __proj: *mut __identity,
) -> *const string {
    __find_if_const_string_ptr_9544(
        __first,
        __last,
        &mut __find_generic_const_string_ptr_7c73_Lambda { __value },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_6c43(
    __first: *const string_view,
    __last: *const string_view,
    __value: *const string,
    __proj: *mut __identity,
) -> *const string_view {
    __find_if_c006(__first, __last, &mut __find_generic_6c43_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_a23b(
    __first: *const string_view,
    __last: *const string_view,
    __value: *const string_view,
    __proj: *mut __identity,
) -> *const string_view {
    __find_if_8350(__first, __last, &mut __find_generic_a23b_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_21e0(
    __first: *mut *mut Generator,
    __last: *mut *mut Generator,
    __value: *const *mut Generator,
    __proj: *mut __identity,
) -> *mut *mut Generator {
    __find_if_bfab(__first, __last, &mut __find_generic_21e0_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_24c4(
    __first: *mut *mut Identifier,
    __last: *mut *mut Identifier,
    __value: *const *mut Identifier,
    __proj: *mut __identity,
) -> *mut *mut Identifier {
    __find_if_52bc(__first, __last, &mut __find_generic_24c4_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_string_ptr_c788(
    __first: *mut string,
    __last: *mut string,
    __value: *const [i8; 15],
    __proj: *mut __identity,
) -> *mut string {
    __find_if_string_ptr_8cb6(__first, __last, &mut __find_generic_string_ptr_c788_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_string_ptr_718b(
    __first: *mut string,
    __last: *mut string,
    __value: *const [i8; 16],
    __proj: *mut __identity,
) -> *mut string {
    __find_if_string_ptr_1950(__first, __last, &mut __find_generic_string_ptr_718b_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_string_ptr_c46d(
    __first: *mut string,
    __last: *mut string,
    __value: *const [i8; 19],
    __proj: *mut __identity,
) -> *mut string {
    __find_if_string_ptr_64ec(__first, __last, &mut __find_generic_string_ptr_c46d_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_string_ptr_c901(
    __first: *mut string,
    __last: *mut string,
    __value: *const [i8; 21],
    __proj: *mut __identity,
) -> *mut string {
    __find_if_string_ptr_6c20(__first, __last, &mut __find_generic_string_ptr_c901_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_string_ptr_d51e(
    __first: *mut string,
    __last: *mut string,
    __value: *const [i8; 23],
    __proj: *mut __identity,
) -> *mut string {
    __find_if_string_ptr_395c(__first, __last, &mut __find_generic_string_ptr_d51e_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_string_ptr_d4dd(
    __first: *mut string,
    __last: *mut string,
    __value: *const [i8; 24],
    __proj: *mut __identity,
) -> *mut string {
    __find_if_string_ptr_6a54(__first, __last, &mut __find_generic_string_ptr_d4dd_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_string_ptr_c8b6(
    __first: *mut string,
    __last: *mut string,
    __value: *const [i8; 29],
    __proj: *mut __identity,
) -> *mut string {
    __find_if_string_ptr_833f(__first, __last, &mut __find_generic_string_ptr_c8b6_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_string_ptr_85bc(
    __first: *mut string,
    __last: *mut string,
    __value: *const [i8; 43],
    __proj: *mut __identity,
) -> *mut string {
    __find_if_string_ptr_bffb(__first, __last, &mut __find_generic_string_ptr_85bc_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_string_view_ptr_1e0d(
    __first: *mut string_view,
    __last: *mut string_view,
    __value: *const string_view,
    __proj: *mut __identity,
) -> *mut string_view {
    __find_if_string_view_ptr_d956(__first, __last, &mut __find_generic_string_view_ptr_1e0d_Lambda { __value }, __proj)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_string_view_ptr_1e0d_Lambda {
    pub __value: *const string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_a23b_Lambda {
    pub __value: *const string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_6c43_Lambda {
    pub __value: *const string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_21e0_Lambda {
    pub __value: *const *mut Generator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_24c4_Lambda {
    pub __value: *const *mut Identifier,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_string_ptr_c788_Lambda {
    pub __value: *const [i8; 15],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_string_ptr_718b_Lambda {
    pub __value: *const [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_string_ptr_c46d_Lambda {
    pub __value: *const [i8; 19],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_string_ptr_c901_Lambda {
    pub __value: *const [i8; 21],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_const_string_ptr_7c73_Lambda {
    pub __value: *const [i8; 21],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_string_ptr_d51e_Lambda {
    pub __value: *const [i8; 23],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_string_ptr_d4dd_Lambda {
    pub __value: *const [i8; 24],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_string_ptr_c8b6_Lambda {
    pub __value: *const [i8; 29],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_string_ptr_85bc_Lambda {
    pub __value: *const [i8; 43],
}

impl __find_generic_const_string_ptr_7c73_Lambda {
    #[inline]
    pub unsafe fn call_string_ref(this: *const Self, __val: *const string) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8(__val, (*this).__value as *const i8)
    }
}

impl __find_generic_6c43_Lambda {
    #[inline]
    pub unsafe fn call_string_view_ref(this: *const Self, __val: string_view) -> bool {
        op_eq_i8_char_traits_i8_1(__val, string::to_string_view((*this).__value))
    }
}

impl __find_generic_a23b_Lambda {
    #[inline]
    pub unsafe fn call_string_view_ref(this: *const Self, __val: string_view) -> bool {
        op_eq_i8_char_traits_i8_1(__val, *(*this).__value)
    }
}

impl __find_generic_21e0_Lambda {
    #[inline]
    pub unsafe fn call_Generator_ptr_ref(this: *const Self, __val: *mut Generator) -> bool { __val == *(*this).__value }
}

impl __find_generic_24c4_Lambda {
    #[inline]
    pub unsafe fn call_Identifier_ptr_ref(this: *const Self, __val: *mut Identifier) -> bool {
        __val == *(*this).__value
    }
}

impl __find_generic_string_ptr_c788_Lambda {
    #[inline]
    pub unsafe fn call_string_ref(this: *const Self, __val: *mut string) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8(__val, (*this).__value as *const i8)
    }
}

impl __find_generic_string_ptr_718b_Lambda {
    #[inline]
    pub unsafe fn call_string_ref(this: *const Self, __val: *mut string) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8(__val, (*this).__value as *const i8)
    }
}

impl __find_generic_string_ptr_c46d_Lambda {
    #[inline]
    pub unsafe fn call_string_ref(this: *const Self, __val: *mut string) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8(__val, (*this).__value as *const i8)
    }
}

impl __find_generic_string_ptr_c901_Lambda {
    #[inline]
    pub unsafe fn call_string_ref(this: *const Self, __val: *mut string) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8(__val, (*this).__value as *const i8)
    }
}

impl __find_generic_string_ptr_d51e_Lambda {
    #[inline]
    pub unsafe fn call_string_ref(this: *const Self, __val: *mut string) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8(__val, (*this).__value as *const i8)
    }
}

impl __find_generic_string_ptr_d4dd_Lambda {
    #[inline]
    pub unsafe fn call_string_ref(this: *const Self, __val: *mut string) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8(__val, (*this).__value as *const i8)
    }
}

impl __find_generic_string_ptr_c8b6_Lambda {
    #[inline]
    pub unsafe fn call_string_ref(this: *const Self, __val: *mut string) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8(__val, (*this).__value as *const i8)
    }
}

impl __find_generic_string_ptr_85bc_Lambda {
    #[inline]
    pub unsafe fn call_string_ref(this: *const Self, __val: *mut string) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8(__val, (*this).__value as *const i8)
    }
}

impl __find_generic_string_view_ptr_1e0d_Lambda {
    #[inline]
    pub unsafe fn call_string_view_ref(this: *const Self, __val: string_view) -> bool {
        op_eq_i8_char_traits_i8_1(__val, *(*this).__value)
    }
}

#[inline]
pub unsafe fn __find_const_string_ptr_f01e(
    __first: *const string,
    __last: *const string,
    __value: *const [i8; 21],
    __proj: *mut __identity,
) -> *const string {
    __find_generic_const_string_ptr_7c73(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_8c1c(
    __first: *const string_view,
    __last: *const string_view,
    __value: *const string,
    __proj: *mut __identity,
) -> *const string_view {
    __find_generic_6c43(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_1f4f(
    __first: *const string_view,
    __last: *const string_view,
    __value: *const string_view,
    __proj: *mut __identity,
) -> *const string_view {
    __find_generic_a23b(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_string_ptr_2771(
    __first: *mut string,
    __last: *mut string,
    __value: *const [i8; 15],
    __proj: *mut __identity,
) -> *mut string {
    __find_generic_string_ptr_c788(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_string_ptr_93c2(
    __first: *mut string,
    __last: *mut string,
    __value: *const [i8; 16],
    __proj: *mut __identity,
) -> *mut string {
    __find_generic_string_ptr_718b(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_string_ptr_7087(
    __first: *mut string,
    __last: *mut string,
    __value: *const [i8; 19],
    __proj: *mut __identity,
) -> *mut string {
    __find_generic_string_ptr_c46d(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_string_ptr_e1c9(
    __first: *mut string,
    __last: *mut string,
    __value: *const [i8; 21],
    __proj: *mut __identity,
) -> *mut string {
    __find_generic_string_ptr_c901(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_string_ptr_8f6c(
    __first: *mut string,
    __last: *mut string,
    __value: *const [i8; 23],
    __proj: *mut __identity,
) -> *mut string {
    __find_generic_string_ptr_d51e(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_string_ptr_62d8(
    __first: *mut string,
    __last: *mut string,
    __value: *const [i8; 24],
    __proj: *mut __identity,
) -> *mut string {
    __find_generic_string_ptr_d4dd(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_string_ptr_527c(
    __first: *mut string,
    __last: *mut string,
    __value: *const [i8; 29],
    __proj: *mut __identity,
) -> *mut string {
    __find_generic_string_ptr_c8b6(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_string_ptr_3947(
    __first: *mut string,
    __last: *mut string,
    __value: *const [i8; 43],
    __proj: *mut __identity,
) -> *mut string {
    __find_generic_string_ptr_85bc(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_string_view_ptr_f413(
    __first: *mut string_view,
    __last: *mut string_view,
    __value: *const string_view,
    __proj: *mut __identity,
) -> *mut string_view {
    __find_generic_string_view_ptr_1e0d(__first, __last, __value, __proj)
}

// trivially equality comparable implementations
#[inline]
pub unsafe fn __find_Generator_ptr_42c7(
    __first: *mut *mut Generator,
    __last: *mut *mut Generator,
    __value: *const *mut Generator,
    p4: __identity,
) -> *mut *mut Generator {
    let mut proj = rt::room!(__identity);
    __find_generic_21e0(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_Identifier_ptr_c325(
    __first: *mut *mut Identifier,
    __last: *mut *mut Identifier,
    __value: *const *mut Identifier,
    p4: __identity,
) -> *mut *mut Identifier {
    let mut proj = rt::room!(__identity);
    __find_generic_24c4(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_u32_u32___identity_0(
    __first: *mut u32,
    __last: *mut u32,
    __value: u32,
    p4: __identity,
) -> *mut u32 {
    let ret_ = __constexpr_wmemchr_u32_u32(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

// public API
#[inline]
pub unsafe fn find_const_string_view_ptr_string(
    __first: *const string_view,
    __last: *const string_view,
    __value: *const string,
) -> *const string_view {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_d5dc(
        __first,
        __find_8c1c(__unwrap_iter_ed84(__first), __unwrap_iter_ed84(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn find_d0eb(
    __first: __wrap_iter_const_string_ptr,
    __last: __wrap_iter_const_string_ptr,
    __value: *const [i8; 21],
) -> __wrap_iter_const_string_ptr {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_a1d4(
        __first,
        __find_const_string_ptr_f01e(__unwrap_iter_bcc3(__first), __unwrap_iter_bcc3(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn find_a73d(
    __first: __wrap_iter_const_string_view_ptr,
    __last: __wrap_iter_const_string_view_ptr,
    __value: *const string_view,
) -> __wrap_iter_const_string_view_ptr {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_2570(
        __first,
        __find_1f4f(__unwrap_iter_43e6(__first), __unwrap_iter_43e6(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn find_e2a1(
    __first: __wrap_iter_Generator_ptr_ptr,
    __last: __wrap_iter_Generator_ptr_ptr,
    __value: *const *mut Generator,
) -> __wrap_iter_Generator_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_dc61(
        __first,
        __find_Generator_ptr_42c7(__unwrap_iter_7938(__first), __unwrap_iter_7938(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_087e(
    __first: __wrap_iter_Identifier_ptr_ptr,
    __last: __wrap_iter_Identifier_ptr_ptr,
    __value: *const *mut Identifier,
) -> __wrap_iter_Identifier_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_b177(
        __first,
        __find_Identifier_ptr_c325(__unwrap_iter_5bfc(__first), __unwrap_iter_5bfc(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn __Cr_find___wrap_iter_string_ptr_i8_array___wrap_iter_string_ptr___wrap_iter_string_ptr_i_5d1d6(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __value: *const [i8; 15],
) -> __wrap_iter_string_ptr {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_ed81(
        __first,
        __find_string_ptr_2771(__unwrap_iter_5fb6(__first), __unwrap_iter_5fb6(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn __Cr_find___wrap_iter_string_ptr_i8_array___wrap_iter_string_ptr___wrap_iter_string_ptr_i_b7807(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __value: *const [i8; 16],
) -> __wrap_iter_string_ptr {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_ed81(
        __first,
        __find_string_ptr_93c2(__unwrap_iter_5fb6(__first), __unwrap_iter_5fb6(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn __Cr_find___wrap_iter_string_ptr_i8_array___wrap_iter_string_ptr___wrap_iter_string_ptr_i_30a91(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __value: *const [i8; 19],
) -> __wrap_iter_string_ptr {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_ed81(
        __first,
        __find_string_ptr_7087(__unwrap_iter_5fb6(__first), __unwrap_iter_5fb6(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn __Cr_find___wrap_iter_string_ptr_i8_array___wrap_iter_string_ptr___wrap_iter_string_ptr_i_88e49(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __value: *const [i8; 21],
) -> __wrap_iter_string_ptr {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_ed81(
        __first,
        __find_string_ptr_e1c9(__unwrap_iter_5fb6(__first), __unwrap_iter_5fb6(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn __Cr_find___wrap_iter_string_ptr_i8_array___wrap_iter_string_ptr___wrap_iter_string_ptr_i_25e31(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __value: *const [i8; 23],
) -> __wrap_iter_string_ptr {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_ed81(
        __first,
        __find_string_ptr_8f6c(__unwrap_iter_5fb6(__first), __unwrap_iter_5fb6(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn __Cr_find___wrap_iter_string_ptr_i8_array___wrap_iter_string_ptr___wrap_iter_string_ptr_i_d7040(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __value: *const [i8; 24],
) -> __wrap_iter_string_ptr {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_ed81(
        __first,
        __find_string_ptr_62d8(__unwrap_iter_5fb6(__first), __unwrap_iter_5fb6(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn __Cr_find___wrap_iter_string_ptr_i8_array___wrap_iter_string_ptr___wrap_iter_string_ptr_i_268d9(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __value: *const [i8; 29],
) -> __wrap_iter_string_ptr {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_ed81(
        __first,
        __find_string_ptr_527c(__unwrap_iter_5fb6(__first), __unwrap_iter_5fb6(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn __Cr_find___wrap_iter_string_ptr_i8_array___wrap_iter_string_ptr___wrap_iter_string_ptr_i_e142a(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __value: *const [i8; 43],
) -> __wrap_iter_string_ptr {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_ed81(
        __first,
        __find_string_ptr_3947(__unwrap_iter_5fb6(__first), __unwrap_iter_5fb6(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn find_d83f(
    __first: __wrap_iter_string_view_ptr,
    __last: __wrap_iter_string_view_ptr,
    __value: *const string_view,
) -> __wrap_iter_string_view_ptr {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_3b1c(
        __first,
        __find_string_view_ptr_f413(__unwrap_iter_6ff0(__first), __unwrap_iter_6ff0(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn find___wrap_iter_u32_ptr_u32(
    __first: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    __value: u32,
) -> __wrap_iter_u32_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_38a5(
        __first,
        __find_u32_u32___identity_0(__unwrap_iter_7b97(__first), __unwrap_iter_7b97(__last), __value, proj),
    )
}
