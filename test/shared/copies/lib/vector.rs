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
    VectorConstructTransactionJSFunction, VectorHeapEntry, VectorI32VectorAllocator, VectorJSObjectHandleAllocator,
    VectorNameHandleAllocator, VectorObjectHandleAllocator,
};

impl rt::Destroy for VectorConstructTransactionJSFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionJSFunction) {
        VectorConstructTransactionJSFunction::destroy(this)
    }
}

impl rt::Destroy for VectorI32VectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32VectorAllocator) { VectorI32VectorAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorJSObjectHandleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorJSObjectHandleAllocator) { VectorJSObjectHandleAllocator::destroy(this) }
}

impl rt::Destroy for VectorNameHandleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNameHandleAllocator) { VectorNameHandleAllocator::destroy(this) }
}

impl rt::Destroy for VectorObjectHandleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorObjectHandleAllocator) { VectorObjectHandleAllocator::destroy(this) }
}

impl rt::Destroy for VectorHeapEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorHeapEntry) { VectorHeapEntry::destroy(this) }
}
