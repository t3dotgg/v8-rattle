//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::vector::{
    VectorConstructTransactionJSFunction, VectorI32Vector, VectorJSObjectHandle, VectorLayoutU16Vector,
    VectorNameHandle, VectorObjectHandle, VectorU16Vector, vector,
};
use crate::src::profiler::heap_snapshot_generator::HeapEntry;

impl rt::Destroy for VectorConstructTransactionJSFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionJSFunction) {
        VectorConstructTransactionJSFunction::destroy(this)
    }
}

impl VectorU16Vector {
    #[inline]
    pub unsafe fn from_initializer_list_u16(__il: initializer_list<vector<u16, allocator<u16>>>) -> Self {
        let mut this = Self { __layout: VectorLayoutU16Vector::new(), _of: std::marker::PhantomData };
        Self::__init_with_size_vector(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }
}

impl rt::Destroy for VectorI32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32Vector) { VectorI32Vector::destroy_2(this) }
}

impl rt::Destroy for VectorJSObjectHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorJSObjectHandle) { VectorJSObjectHandle::destroy(this) }
}

impl rt::Destroy for VectorNameHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNameHandle) { VectorNameHandle::destroy(this) }
}

impl rt::Destroy for VectorObjectHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorObjectHandle) { VectorObjectHandle::destroy(this) }
}

impl rt::Destroy for vector<*mut HeapEntry, allocator<*mut HeapEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut HeapEntry, allocator<*mut HeapEntry>>) {
        vector::<*mut HeapEntry, allocator<*mut HeapEntry>>::destroy(this)
    }
}
