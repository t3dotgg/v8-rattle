//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/valid_range.h

use crate::include::v8_persistent_handle::Global_Context;
use crate::test_::common::copies::lib::__iterator::wrap_iter::__wrap_iter_TestProperty_ptr;
use crate::test_::common::copies::lib::__memory::pointer_traits::{
    __to_address_Global_Context, __to_address___wrap_iter_TestProperty_ptr_0,
};

// This function allows the compiler to assume that [__first, __last) is a valid range as defined above.
//
// In practice, we only add explicit assumptions for bullets (1) and (3). These assumptions allow (currently only
// clang-based compilers) to auto-vectorize algorithms that contain early returns.
#[inline]
pub unsafe fn __assume_valid_range_7e11(
    __first: *mut __wrap_iter_TestProperty_ptr,
    __last: *mut __wrap_iter_TestProperty_ptr,
) {
    std::convert::identity(__to_address___wrap_iter_TestProperty_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_TestProperty_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_29f7(__first: *mut *mut Global_Context, __last: *mut *mut Global_Context) {
    std::convert::identity(__to_address_Global_Context(*__first));
    std::convert::identity(__to_address_Global_Context(*__last));
}
