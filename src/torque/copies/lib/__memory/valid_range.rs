//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/valid_range.h

use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_string_ptr};
use crate::src::torque::copies::lib::__iterator::wrap_iter::{__wrap_iter_Block_ptr_ptr, __wrap_iter_ExternMacro_ptr_ptr};
use crate::src::torque::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69, __to_address_2869,
    __to_address___wrap_iter_Block_ptr_ptr_0, __to_address___wrap_iter_const_i8_ptr_0,
    __to_address___wrap_iter_string_ptr_0, __to_address_const_i8_ptr,
};
use crate::src::torque::types::Type;

// This function allows the compiler to assume that [__first, __last) is a valid range as defined above.
//
// In practice, we only add explicit assumptions for bullets (1) and (3). These assumptions allow (currently only
// clang-based compilers) to auto-vectorize algorithms that contain early returns.
#[inline]
pub unsafe fn __assume_valid_range_i8_ptr_ptr_ref_i8_ptr_ptr_ref(
    __first: *mut *const *const i8,
    __last: *mut *const *const i8,
) {
    std::convert::identity(__to_address_const_i8_ptr(*__first));
    std::convert::identity(__to_address_const_i8_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_Type_ptr_ptr_ref_2d21(
    __first: *mut *mut *const Type,
    __last: *mut *mut *const Type,
) {
    std::convert::identity(__Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69(*__first));
    std::convert::identity(__Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_53d1(__first: *mut __wrap_iter_const_i8_ptr, __last: *mut __wrap_iter_const_i8_ptr) {
    std::convert::identity(__to_address___wrap_iter_const_i8_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_const_i8_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_4fb6(
    __first: *mut __wrap_iter_ExternMacro_ptr_ptr,
    __last: *mut __wrap_iter_ExternMacro_ptr_ptr,
) {
    std::convert::identity(__to_address_2869(*__first));
    std::convert::identity(__to_address_2869(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_3ddc(__first: *mut __wrap_iter_string_ptr, __last: *mut __wrap_iter_string_ptr) {
    std::convert::identity(__to_address___wrap_iter_string_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_string_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_8f08(
    __first: *mut __wrap_iter_Block_ptr_ptr,
    __last: *mut __wrap_iter_Block_ptr_ptr,
) {
    std::convert::identity(__to_address___wrap_iter_Block_ptr_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_Block_ptr_ptr_0(*__last));
}
