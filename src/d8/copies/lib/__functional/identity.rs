// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/identity.h

use crate::include::v8_persistent_handle::Global_ArrayBuffer;
use crate::lib::__functional::identity::__identity;

impl __identity {
    #[inline]
    pub unsafe fn call_Global_ArrayBuffer_ref(self, __t: *mut Global_ArrayBuffer) -> *mut Global_ArrayBuffer { __t }
}
