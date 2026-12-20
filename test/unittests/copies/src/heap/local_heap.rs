// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/local-heap-inl.h

use crate::src::heap::local_heap::{ExecuteMainThreadWhileParkedClosure, ExecuteWhileParkedClosure, LocalHeap};
use crate::test_::unittests::heap::concurrent_allocation_unittest::ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure;
use crate::test_::unittests::heap::heap_unittest::TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure;

impl ExecuteWhileParkedClosure<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure> {
    #[inline]
    pub unsafe fn call_test_body_closure(this: *mut Self) {
        LocalHeap::park_and_execute_callback_test_body_closure::<
            TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure,
        >((*this).this_, (*this).callback);
    }
}

impl
    ExecuteMainThreadWhileParkedClosure<
        ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure,
    >
{
    #[inline]
    pub unsafe fn call_test_body_closure(this: *mut Self) {
        LocalHeap::park_and_execute_callback_test_body_closure::<
            ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure,
        >((*this).this_, (*this).callback);
    }
}
