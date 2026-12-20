// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ranges/data.h

use crate::lib::__ranges::data::__fn;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;

impl __fn {
    #[inline]
    pub unsafe fn call_ZoneBuffer_ref(self, __t: *mut ZoneBuffer) -> *mut u8 { ZoneBuffer::data(__t) }
}
