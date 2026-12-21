//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::lib::memory::allocator;
use crate::lib::vector::{VectorConstructTransactionStrPairI32, VectorStrPairI32, vector};
use crate::src::compiler::code_assembler::CodeAssemblerLabel;
use rt::{Place as _, Ptr, Text as _};

impl rt::Destroy for VectorConstructTransactionStrPairI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStrPairI32) {
        VectorConstructTransactionStrPairI32::destroy(&*this)
    }
}

impl rt::Destroy for VectorStrPairI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStrPairI32) { VectorStrPairI32::destroy(&*this) }
}

impl rt::Destroy for vector<Ptr<CodeAssemblerLabel>, allocator<Ptr<CodeAssemblerLabel>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<CodeAssemblerLabel>, allocator<Ptr<CodeAssemblerLabel>>>) {
        vector::<Ptr<CodeAssemblerLabel>, allocator<Ptr<CodeAssemblerLabel>>>::destroy(&*this)
    }
}
