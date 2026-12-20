//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::lib::vector::{
    VectorCodeAssemblerLabelPtrAllocator, VectorConstructTransactionStrPairAllocatorI32, VectorStrPairAllocatorI32,
};

impl rt::Destroy for VectorConstructTransactionStrPairAllocatorI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStrPairAllocatorI32) {
        VectorConstructTransactionStrPairAllocatorI32::destroy(this)
    }
}

impl rt::Destroy for VectorStrPairAllocatorI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStrPairAllocatorI32) { VectorStrPairAllocatorI32::destroy(this) }
}

impl rt::Destroy for VectorCodeAssemblerLabelPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorCodeAssemblerLabelPtrAllocator) {
        VectorCodeAssemblerLabelPtrAllocator::destroy(this)
    }
}
