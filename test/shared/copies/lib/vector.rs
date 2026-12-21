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
use crate::lib::vector::{
    VectorConstructTransactionJSFunction, VectorI32Vector, VectorJSObjectHandle, VectorNameHandle, VectorObjectHandle,
    vector,
};
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use rt::{Place as _, Ptr, Text as _};

impl rt::Destroy for VectorConstructTransactionJSFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionJSFunction) {
        VectorConstructTransactionJSFunction::destroy(&*this)
    }
}

impl rt::Destroy for VectorI32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32Vector) { VectorI32Vector::destroy_2(&*this) }
}

impl rt::Destroy for VectorJSObjectHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorJSObjectHandle) { VectorJSObjectHandle::destroy(&*this) }
}

impl rt::Destroy for VectorNameHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNameHandle) { VectorNameHandle::destroy(&*this) }
}

impl rt::Destroy for VectorObjectHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorObjectHandle) { VectorObjectHandle::destroy(&*this) }
}

impl rt::Destroy for vector<Ptr<HeapEntry>, allocator<Ptr<HeapEntry>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<HeapEntry>, allocator<Ptr<HeapEntry>>>) {
        vector::<Ptr<HeapEntry>, allocator<Ptr<HeapEntry>>>::destroy(&*this)
    }
}
