// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/invoke.h

use crate::lib::mutex::mutex;
use crate::third_party::wasm_api::wasm::{Engine, Shared};
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __invoke(
    __args: Option<unsafe fn(*mut Engine, *mut Shared, *mut mutex, i32)>,
    __args_2: Ptr<Engine>,
    __args_3: Ptr<Shared>,
    __args_4: Ptr<mutex>,
    __args_5: i32,
) {
    rt::known(__args)(__args_2.raw(), __args_3.raw(), __args_4.raw(), __args_5);
}
