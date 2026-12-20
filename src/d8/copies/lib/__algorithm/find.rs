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

use crate::include::v8_local_handle::Local_ArrayBuffer;
use crate::include::v8_persistent_handle::{Global_ArrayBuffer, PersistentBase_ArrayBuffer};
use crate::lib::__functional::identity::__identity;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_Global_ArrayBuffer_ptr;
use crate::src::d8::copies::lib::__algorithm::find_if::__find_if_a307;
use crate::src::d8::copies::lib::__algorithm::unwrap_iter::{__rewrap_iter_8535, __unwrap_iter_8f60};

// generic implementation
#[inline]
pub unsafe fn __find_generic_ac3d(
    __first: *mut Global_ArrayBuffer,
    __last: *mut Global_ArrayBuffer,
    __value: *const Local_ArrayBuffer,
    __proj: *mut __identity,
) -> *mut Global_ArrayBuffer {
    __find_if_a307(__first, __last, &mut __find_generic_ac3d_Lambda { __value }, __proj)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_ac3d_Lambda {
    pub __value: *const Local_ArrayBuffer,
}

impl __find_generic_ac3d_Lambda {
    #[inline]
    pub unsafe fn call_Global_ArrayBuffer_ref(this: *const Self, __val: *mut Global_ArrayBuffer) -> bool {
        PersistentBase_ArrayBuffer::op_eq_ArrayBuffer(__val as *const PersistentBase_ArrayBuffer, (*this).__value)
    }
}

#[inline]
pub unsafe fn __find_7be3(
    __first: *mut Global_ArrayBuffer,
    __last: *mut Global_ArrayBuffer,
    __value: *const Local_ArrayBuffer,
    __proj: *mut __identity,
) -> *mut Global_ArrayBuffer {
    __find_generic_ac3d(__first, __last, __value, __proj)
}

// public API
#[inline]
pub unsafe fn find_bb27(
    __first: __wrap_iter_Global_ArrayBuffer_ptr,
    __last: __wrap_iter_Global_ArrayBuffer_ptr,
    __value: *const Local_ArrayBuffer,
) -> __wrap_iter_Global_ArrayBuffer_ptr {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_8535(
        __first,
        __find_7be3(__unwrap_iter_8f60(__first), __unwrap_iter_8f60(__last), __value, &raw mut proj),
    )
}
