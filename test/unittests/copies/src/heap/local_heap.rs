// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/local-heap-inl.h

use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::ParkedScope;
use crate::test_::unittests::api::isolate_unittest::IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure;
use crate::test_::unittests::heap::concurrent_allocation_unittest::{
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure,
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2,
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure,
    ConcurrentBlackAllocationThreadRunClosure,
};
use crate::test_::unittests::heap::heap_allocator_unittest::HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure;
use crate::test_::unittests::heap::local_handles_unittest::LocalHandlesThreadRunClosure;
use crate::test_::unittests::heap::persistent_handles_unittest::PersistentHandlesThreadRunClosure;
use crate::test_::unittests::heap::shared_heap_unittest::{
    SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure,
    SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure,
    SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure,
};
use crate::test_::unittests::strings::shared_strings_unittest::{
    IsolateParkOnDisposeWrapperClosure, SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure,
};
use rt::{Place as _, Ptr, Text as _};

impl LocalHeap {
    #[inline(always)]
    pub unsafe fn park_and_execute_callback_test_body_closure(
        &self,
        callback: IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure,
    ) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_run_closure_2(&self, callback: ConcurrentBlackAllocationThreadRunClosure) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_test_body_closure_2(
        &self,
        callback: ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure,
    ) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_test_body_closure_3(
        &self,
        callback: ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2,
    ) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_test_body_closure_4(
        &self,
        callback: ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure,
    ) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_test_body_closure_5(
        &self,
        callback: HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure,
    ) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_run_closure_3(&self, callback: LocalHandlesThreadRunClosure) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_run_closure_4(&self, callback: PersistentHandlesThreadRunClosure) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_test_body_closure_6(
        &self,
        callback: SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure,
    ) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call(parked.p());
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_test_body_closure_7(
        &self,
        callback: SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure,
    ) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call(parked.p());
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_test_body_closure_8(
        &self,
        callback: SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure,
    ) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call(parked.p());
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_test_body_closure_9(
        &self,
        callback: SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure,
    ) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call(parked.p());
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_test_body_closure_10(
        &self,
        callback: SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure,
    ) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_test_body_closure_11(
        &self,
        callback: SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure,
    ) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call(parked.p());
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_test_body_closure_12(
        &self,
        callback: SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure,
    ) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call(parked.p());
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_test_body_closure_13(
        &self,
        callback: SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure,
    ) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_isolate_park_on_dispose_wrapper_closure(
        &self,
        callback: IsolateParkOnDisposeWrapperClosure,
    ) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }
}
