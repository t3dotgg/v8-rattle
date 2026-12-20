// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/local-isolate-inl.h

use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::heap::local_heap::LocalHeap;
use crate::test_::unittests::heap::concurrent_allocation_unittest::{
    ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_TestBody_Lambda,
    ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_335,
    ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_339,
    ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_TestBody_Lambda,
};
use crate::test_::unittests::heap::heap_allocator_unittest::HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_TestBody_Lambda;
use crate::test_::unittests::heap::shared_heap_unittest::{
    ConcurrentThread_StateWithHandle_Run_Lambda, ConcurrentThread_StateWithRawPointer_Run_Lambda,
    SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_TestBody_Lambda,
    SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_TestBody_Lambda,
    SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_TestBody_Lambda,
    SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_TestBody_Lambda,
    SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_TestBody_Lambda,
    SharedHeapTest_SharedCollectionWithMultipleClients_Test_TestBody_Lambda,
    SharedHeapTest_SharedCollectionWithOneClient_Test_TestBody_Lambda,
};
use crate::test_::unittests::strings::shared_strings_unittest::{
    IsolateParkOnDisposeWrapper_dtor_Lambda,
    SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_TestBody_Lambda,
};

impl LocalIsolate {
    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_3a409(
        this: *mut Self,
        callback: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_TestBody_Lambda,
    ) {
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_d190d(&raw mut (*this).heap_, callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_0c317(
        this: *mut Self,
        callback: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_335,
    ) {
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_0687f(&raw mut (*this).heap_, callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_69c54(
        this: *mut Self,
        callback: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_339,
    ) {
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_0947c(&raw mut (*this).heap_, callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_71124(
        this: *mut Self,
        callback: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_TestBody_Lambda,
    ) {
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_d79a7(&raw mut (*this).heap_, callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_8e949(
        this: *mut Self,
        callback: HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_TestBody_Lambda,
    ) {
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_e8aee(&raw mut (*this).heap_, callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_b244c(
        this: *mut Self,
        callback: SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_TestBody_Lambda,
    ) {
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_78a51(&raw mut (*this).heap_, callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_5016b(
        this: *mut Self,
        callback: SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_TestBody_Lambda,
    ) {
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_8b91e(&raw mut (*this).heap_, callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_8fe7b(
        this: *mut Self,
        callback: SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_TestBody_Lambda,
    ) {
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_55ab5(&raw mut (*this).heap_, callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_b183a(
        this: *mut Self,
        callback: SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_TestBody_Lambda,
    ) {
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_ba570(&raw mut (*this).heap_, callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_78234(
        this: *mut Self,
        callback: SharedHeapTest_SharedCollectionWithOneClient_Test_TestBody_Lambda,
    ) {
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_b6bbe(&raw mut (*this).heap_, callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_69526(
        this: *mut Self,
        callback: SharedHeapTest_SharedCollectionWithMultipleClients_Test_TestBody_Lambda,
    ) {
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_8a7a5(&raw mut (*this).heap_, callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_e3a66(
        this: *mut Self,
        callback: ConcurrentThread_StateWithHandle_Run_Lambda,
    ) {
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_0dca7(&raw mut (*this).heap_, callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_05077(
        this: *mut Self,
        callback: ConcurrentThread_StateWithRawPointer_Run_Lambda,
    ) {
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_ef5e4(&raw mut (*this).heap_, callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_56db0(
        this: *mut Self,
        callback: SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_TestBody_Lambda,
    ) {
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_aedd9(&raw mut (*this).heap_, callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_95456(
        this: *mut Self,
        callback: SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_TestBody_Lambda,
    ) {
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_a50a2(&raw mut (*this).heap_, callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_70d99(
        this: *mut Self,
        callback: IsolateParkOnDisposeWrapper_dtor_Lambda,
    ) {
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_6ac59(&raw mut (*this).heap_, callback);
    }
}
