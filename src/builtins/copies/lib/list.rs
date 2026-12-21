// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/list

use crate::lib::list::list;
use crate::lib::memory::allocator;
use crate::src::compiler::code_assembler::CodeAssemblerLabel;
use rt::{Place as _, Ptr, Text as _};

impl rt::Destroy for list<CodeAssemblerLabel, allocator<CodeAssemblerLabel>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<CodeAssemblerLabel, allocator<CodeAssemblerLabel>>) {
        list::<CodeAssemblerLabel, allocator<CodeAssemblerLabel>>::destroy::<()>(&*this)
    }
}
