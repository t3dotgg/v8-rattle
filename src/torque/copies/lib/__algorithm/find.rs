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

use crate::lib::__algorithm::find::{
    __find_generic_Lambda, __find_generic_const_i8_ptr_ptr_09ec_Lambda, __find_generic_const_i8_ptr_ptr_62c5_Lambda,
};
use crate::lib::__algorithm::unwrap_iter::{
    __Cr___rewrap_iter_T_T_75_b84a3, __Cr___rewrap_iter_T_T_75_fbe6d, __Cr___unwrap_iter_T_62_5a597,
    __Cr___unwrap_iter_T_62_94129,
};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8};
use crate::lib::string_view::basic_string_view;
use crate::src::torque::copies::lib::__algorithm::find_if::{
    __find_if_Type_ptr_ptr_3482, __find_if_const_i8_ptr_ptr_7357, __find_if_const_i8_ptr_ptr_b40b,
};
use crate::src::torque::copies::lib::string_view::op_eq_i8_char_traits_i8_1;
use crate::src::torque::types::Type;

/// generic implementation
#[inline]
pub unsafe fn __find_generic_const_i8_ptr_ptr_09ec(
    __first: *const *const i8,
    __last: *const *const i8,
    __value: *const basic_string<i8>,
    __proj: __identity,
) -> *const *const i8 {
    __find_if_const_i8_ptr_ptr_7357(
        __first,
        __last,
        &mut __find_generic_const_i8_ptr_ptr_09ec_Lambda { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_const_i8_ptr_ptr_62c5(
    __first: *const *const i8,
    __last: *const *const i8,
    __value: *const basic_string_view<i8, char_traits_i8>,
    __proj: __identity,
) -> *const *const i8 {
    __find_if_const_i8_ptr_ptr_b40b(
        __first,
        __last,
        &mut __find_generic_const_i8_ptr_ptr_62c5_Lambda { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_Type_ptr_ptr_740c(
    __first: *mut *const Type,
    __last: *mut *const Type,
    __value: *const *const Type,
    __proj: __identity,
) -> *mut *const Type {
    __find_if_Type_ptr_ptr_3482(
        __first,
        __last,
        &mut __find_generic_Lambda::<*mut *const Type, *const Type> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

impl __find_generic_const_i8_ptr_ptr_09ec_Lambda {
    #[inline]
    pub unsafe fn __Cr_call_i8_ptr_ref_i8_ptr_ref_const_55_29f4c(this: *const Self, __val: *const i8) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8((*this).__value, __val)
    }
}

impl __find_generic_const_i8_ptr_ptr_62c5_Lambda {
    #[inline]
    pub unsafe fn __Cr_call_i8_ptr_ref_i8_ptr_ref_const_55_43c67(this: *const Self, __val: *const i8) -> bool {
        op_eq_i8_char_traits_i8_1(
            *(*this).__value,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_5b92d(__val),
        )
    }
}

#[inline]
pub unsafe fn __find_const_i8_ptr_ptr_44de(
    __first: *const *const i8,
    __last: *const *const i8,
    __value: *const basic_string<i8>,
    __proj: __identity,
) -> *const *const i8 {
    __find_generic_const_i8_ptr_ptr_09ec(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_const_i8_ptr_ptr_7599(
    __first: *const *const i8,
    __last: *const *const i8,
    __value: *const basic_string_view<i8, char_traits_i8>,
    __proj: __identity,
) -> *const *const i8 {
    __find_generic_const_i8_ptr_ptr_62c5(__first, __last, __value, __proj)
}

/// trivially equality comparable implementations
#[inline]
pub unsafe fn __find_const_Type_ptr_af47(
    __first: *mut *const Type,
    __last: *mut *const Type,
    __value: *const *const Type,
    p4: __identity,
) -> *mut *const Type {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let proj = rt::room!(__identity);
    __find_generic_Type_ptr_ptr_740c(__first, __last, __value, proj)
}

/// public API
#[inline]
pub unsafe fn find_const_i8_ptr_ptr_string(
    __first: *const *const i8,
    __last: *const *const i8,
    __value: *const basic_string<i8>,
) -> *const *const i8 {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_fbe6d::<*const i8>(
        __first,
        __find_const_i8_ptr_ptr_44de(
            __Cr___unwrap_iter_T_62_5a597::<*const *const i8>(__first),
            __Cr___unwrap_iter_T_62_5a597::<*const *const i8>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_const_i8_ptr_ptr_string_view(
    __first: *const *const i8,
    __last: *const *const i8,
    __value: *const basic_string_view<i8, char_traits_i8>,
) -> *const *const i8 {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_fbe6d::<*const i8>(
        __first,
        __find_const_i8_ptr_ptr_7599(
            __Cr___unwrap_iter_T_62_5a597::<*const *const i8>(__first),
            __Cr___unwrap_iter_T_62_5a597::<*const *const i8>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_7944(
    __first: __wrap_iter<*mut *const Type>,
    __last: __wrap_iter<*mut *const Type>,
    __value: *const *const Type,
) -> __wrap_iter<*mut *const Type> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_b84a3::<*const Type>(
        __first,
        __find_const_Type_ptr_af47(
            __Cr___unwrap_iter_T_62_94129::<*mut *const Type>(__first),
            __Cr___unwrap_iter_T_62_94129::<*mut *const Type>(__last),
            __value,
            proj,
        ),
    )
}
