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

impl rt::Destroy for VectorConstructTransactionStrPairI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStrPairI32) {
        VectorConstructTransactionStrPairI32::destroy(this)
    }
}

impl rt::Destroy for VectorStrPairI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStrPairI32) { VectorStrPairI32::destroy(this) }
}

impl rt::Destroy for vector<*mut CodeAssemblerLabel, allocator<*mut CodeAssemblerLabel>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut CodeAssemblerLabel, allocator<*mut CodeAssemblerLabel>>) {
        vector::<*mut CodeAssemblerLabel, allocator<*mut CodeAssemblerLabel>>::destroy(this)
    }
}
