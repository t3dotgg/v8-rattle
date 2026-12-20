//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/valid_range.h

use crate::experimental::redline::commands::selftest_selection::UngeneratedKind;
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Binding_ptr_ptr, __wrap_iter_BuiltinFunction_ptr, __wrap_iter_KnownKey_ptr,
    __wrap_iter_PrivateName_ptr, __wrap_iter_Statement_ptr_ptr, __wrap_iter_Variable_ptr, __wrap_iter_const_Member_ptr,
    __wrap_iter_const_ParamSpec_ptr, __wrap_iter_const_PrivateName_ptr,
};
use crate::experimental::redline::copies::lib::__memory::pointer_traits::{
    __to_address_2408, __to_address_9f15, __to_address_Generator_ptr, __to_address_Identifier_ptr,
    __to_address___wrap_iter_Binding_ptr_ptr_0, __to_address___wrap_iter_KnownKey_ptr_0,
    __to_address___wrap_iter_PrivateName_ptr_0, __to_address___wrap_iter_Statement_ptr_ptr_0,
    __to_address___wrap_iter_Variable_ptr_0, __to_address___wrap_iter_const_Member_ptr_0,
    __to_address_const_UngeneratedKind, __to_address_d24b,
};
use crate::experimental::redline::fast::ast::Identifier;
use crate::experimental::redline::generators::generator::Generator;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_string_ptr, __wrap_iter_usize_ptr};
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_u32_ptr;
use crate::src::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_const_i8_ptr_i8_ptr_ptr_141_1d50c, __to_address___wrap_iter_string_ptr_0,
    __to_address___wrap_iter_u32_ptr_0, __to_address___wrap_iter_usize_ptr_0, __to_address_const_string_view,
    __to_address_string_view,
};

// This function allows the compiler to assume that [__first, __last) is a valid range as defined above.
//
// In practice, we only add explicit assumptions for bullets (1) and (3). These assumptions allow (currently only
// clang-based compilers) to auto-vectorize algorithms that contain early returns.
#[inline]
pub unsafe fn __assume_valid_range_i8_ptr_ptr_ref_i8_ptr_ptr_ref(
    __first: *mut *const *const i8,
    __last: *mut *const *const i8,
) {
    std::convert::identity(__Cr___to_address_const_i8_ptr_i8_ptr_ptr_141_1d50c(*__first));
    std::convert::identity(__Cr___to_address_const_i8_ptr_i8_ptr_ptr_141_1d50c(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_01c8(__first: *mut *const UngeneratedKind, __last: *mut *const UngeneratedKind) {
    std::convert::identity(__to_address_const_UngeneratedKind(*__first));
    std::convert::identity(__to_address_const_UngeneratedKind(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_0845(__first: *mut *const string_view, __last: *mut *const string_view) {
    std::convert::identity(__to_address_const_string_view(*__first));
    std::convert::identity(__to_address_const_string_view(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_7202(__first: *mut *mut *mut Generator, __last: *mut *mut *mut Generator) {
    std::convert::identity(__to_address_Generator_ptr(*__first));
    std::convert::identity(__to_address_Generator_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_b330(__first: *mut *mut *mut Identifier, __last: *mut *mut *mut Identifier) {
    std::convert::identity(__to_address_Identifier_ptr(*__first));
    std::convert::identity(__to_address_Identifier_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_adbc(
    __first: *mut __wrap_iter_const_Member_ptr,
    __last: *mut __wrap_iter_const_Member_ptr,
) {
    std::convert::identity(__to_address___wrap_iter_const_Member_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_const_Member_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_0445(
    __first: *mut __wrap_iter_const_ParamSpec_ptr,
    __last: *mut __wrap_iter_const_ParamSpec_ptr,
) {
    std::convert::identity(__to_address_d24b(*__first));
    std::convert::identity(__to_address_d24b(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_a694(
    __first: *mut __wrap_iter_const_PrivateName_ptr,
    __last: *mut __wrap_iter_const_PrivateName_ptr,
) {
    std::convert::identity(__to_address_9f15(*__first));
    std::convert::identity(__to_address_9f15(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_a508(
    __first: *mut __wrap_iter_BuiltinFunction_ptr,
    __last: *mut __wrap_iter_BuiltinFunction_ptr,
) {
    std::convert::identity(__to_address_2408(*__first));
    std::convert::identity(__to_address_2408(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_07d9(__first: *mut __wrap_iter_KnownKey_ptr, __last: *mut __wrap_iter_KnownKey_ptr) {
    std::convert::identity(__to_address___wrap_iter_KnownKey_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_KnownKey_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_3544(
    __first: *mut __wrap_iter_PrivateName_ptr,
    __last: *mut __wrap_iter_PrivateName_ptr,
) {
    std::convert::identity(__to_address___wrap_iter_PrivateName_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_PrivateName_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_cc10(__first: *mut __wrap_iter_Variable_ptr, __last: *mut __wrap_iter_Variable_ptr) {
    std::convert::identity(__to_address___wrap_iter_Variable_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_Variable_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_d48b(
    __first: *mut __wrap_iter_Binding_ptr_ptr,
    __last: *mut __wrap_iter_Binding_ptr_ptr,
) {
    std::convert::identity(__to_address___wrap_iter_Binding_ptr_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_Binding_ptr_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_3039(
    __first: *mut __wrap_iter_Statement_ptr_ptr,
    __last: *mut __wrap_iter_Statement_ptr_ptr,
) {
    std::convert::identity(__to_address___wrap_iter_Statement_ptr_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_Statement_ptr_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_b136(__first: *mut __wrap_iter_string_ptr, __last: *mut __wrap_iter_string_ptr) {
    std::convert::identity(__to_address___wrap_iter_string_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_string_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_a8e1(__first: *mut __wrap_iter_u32_ptr, __last: *mut __wrap_iter_u32_ptr) {
    std::convert::identity(__to_address___wrap_iter_u32_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_u32_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_cbba(__first: *mut __wrap_iter_usize_ptr, __last: *mut __wrap_iter_usize_ptr) {
    std::convert::identity(__to_address___wrap_iter_usize_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_usize_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_635d(__first: *mut *mut string_view, __last: *mut *mut string_view) {
    std::convert::identity(__to_address_string_view(*__first));
    std::convert::identity(__to_address_string_view(*__last));
}
