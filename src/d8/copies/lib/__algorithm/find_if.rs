// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find_if.h

use crate::include::v8_persistent_handle::Global_ArrayBuffer;
use crate::lib::__functional::identity::__identity;
use crate::src::d8::copies::lib::__algorithm::find::__find_generic_ac3d_Lambda;
use crate::src::d8::copies::lib::__memory::valid_range::__assume_valid_range_29ba;
use crate::src::d8::copies::lib::__type_traits::invoke::{__invoke_Lambda_ref_1c04, __invoke___identity_ref_0a2c};

#[inline]
pub unsafe fn __find_if_a307(
    mut __first: *mut Global_ArrayBuffer,
    mut __last: *mut Global_ArrayBuffer,
    __pred: *mut __find_generic_ac3d_Lambda,
    __proj: *mut __identity,
) -> *mut Global_ArrayBuffer {
    __assume_valid_range_29ba(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_1c04(__pred, __invoke___identity_ref_0a2c(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}
