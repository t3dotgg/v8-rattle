// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/operations.h

use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_script::Module;
use crate::lib::__functional::operations::__Cr_equal_to_7c429;

impl __Cr_equal_to_7c429<Global<Module>> {
    #[inline]
    pub unsafe fn call_Global_Module_ref(self, __x: *const Global<Module>, __y: *const Global<Module>) -> bool {
        PersistentBase::<Module>::op_eq(__x as *const PersistentBase<Module>, __y as *const PersistentBase<Module>)
    }
}
