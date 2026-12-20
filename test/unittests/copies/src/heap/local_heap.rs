// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/local-heap-inl.h

use crate::lib::__vector::vector::{vector_1b15, vector_1f53, vector_unique_ptr_InfiniteLooperThread};
use crate::src::base::thread_id::ThreadId;
use crate::src::heap::base::stack::Stack;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::{
    LocalHeap, LocalHeap_ExecuteMainThreadWhileParked_Lambda, LocalHeap_ExecuteWhileParked_Lambda,
};
use crate::src::heap::parked_scope::{ParkedScope, ParkingThread_ParkedJoinAll_Lambda};
use crate::test_::unittests::api::isolate_unittest::IsolateTest_CrashKeyCallbacksWorkerThread_Test_TestBody_Lambda;
use crate::test_::unittests::heap::concurrent_allocation_unittest::{
    ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_TestBody_Lambda,
    ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_335,
    ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_339,
    ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_TestBody_Lambda,
    ConcurrentBlackAllocationThread_Run_Lambda,
};
use crate::test_::unittests::heap::heap_allocator_unittest::HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_TestBody_Lambda;
use crate::test_::unittests::heap::heap_unittest::TestWithHeapInternals_GarbageCollectionWithLocalHeap_Test_TestBody_Lambda;
use crate::test_::unittests::heap::local_handles_unittest::LocalHandlesThread_Run_Lambda;
use crate::test_::unittests::heap::persistent_handles_unittest::PersistentHandlesThread_Run_Lambda;
use crate::test_::unittests::heap::shared_heap_unittest::{
    ConcurrentThread_Run_Lambda, SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_TestBody_Lambda,
    SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_TestBody_Lambda,
    SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_TestBody_Lambda,
    SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_TestBody_Lambda,
    SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_TestBody_Lambda,
    SharedHeapTest_SharedCollectionWithMultipleClients_Test_TestBody_Lambda,
    SharedHeapTest_SharedCollectionWithOneClient_Test_TestBody_Lambda, StateWithHandle, StateWithRawPointer,
};
use crate::test_::unittests::strings::shared_strings_unittest::{
    IsolateParkOnDisposeWrapper_dtor_Lambda,
    SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_TestBody_Lambda,
};

impl LocalHeap {
    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_3bd4d(
        this: *mut Self,
        callback: ParkingThread_ParkedJoinAll_Lambda<vector_1f53>,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        ParkingThread_ParkedJoinAll_Lambda::<vector_1f53>::internal_call_ParkedScope_ref_const_968f1(
            &raw const callback,
            &raw const parked,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_5c390(
        this: *mut Self,
        callback: IsolateTest_CrashKeyCallbacksWorkerThread_Test_TestBody_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        IsolateTest_CrashKeyCallbacksWorkerThread_Test_TestBody_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_65372(
        this: *mut Self,
        callback: ConcurrentBlackAllocationThread_Run_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        ConcurrentBlackAllocationThread_Run_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_6e043(
        this: *mut Self,
        callback: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_TestBody_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_TestBody_Lambda::call(
            &raw const callback,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_0c3cf(
        this: *mut Self,
        callback: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_339,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_339::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_e7e57(
        this: *mut Self,
        callback: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_TestBody_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_TestBody_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_a093d(
        this: *mut Self,
        callback: HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_TestBody_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_TestBody_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_5728f(
        this: *mut Self,
        callback: LocalHandlesThread_Run_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        LocalHandlesThread_Run_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_aa0e3(
        this: *mut Self,
        callback: PersistentHandlesThread_Run_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        PersistentHandlesThread_Run_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_d56b8(
        this: *mut Self,
        callback: SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_TestBody_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_TestBody_Lambda::call(
            &raw const callback,
            &raw const parked,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_45b10(
        this: *mut Self,
        callback: SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_TestBody_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_TestBody_Lambda::call(
            &raw const callback,
            &raw const parked,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_c4e66(
        this: *mut Self,
        callback: SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_TestBody_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_TestBody_Lambda::call(
            &raw const callback,
            &raw const parked,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_ed0bf(
        this: *mut Self,
        callback: SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_TestBody_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_TestBody_Lambda::call(
            &raw const callback,
            &raw const parked,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_7a0ad(
        this: *mut Self,
        callback: SharedHeapTest_SharedCollectionWithOneClient_Test_TestBody_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        SharedHeapTest_SharedCollectionWithOneClient_Test_TestBody_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_ef12f(
        this: *mut Self,
        callback: SharedHeapTest_SharedCollectionWithMultipleClients_Test_TestBody_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        SharedHeapTest_SharedCollectionWithMultipleClients_Test_TestBody_Lambda::call(
            &raw const callback,
            &raw const parked,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_8f1b8(
        this: *mut Self,
        callback: SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_TestBody_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_TestBody_Lambda::call(
            &raw const callback,
            &raw const parked,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_a322c(
        this: *mut Self,
        callback: SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_TestBody_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_TestBody_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_9b6be(
        this: *mut Self,
        callback: IsolateParkOnDisposeWrapper_dtor_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        IsolateParkOnDisposeWrapper_dtor_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWithStackMarker_Lambda_Lambda_77_fa9c4(
        this: *mut Self,
        callback: LocalHeap_ExecuteWhileParked_Lambda<PersistentHandlesThread_Run_Lambda>,
    ) {
        if Self::is_main_thread(this) {
            Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_ef517(Heap::stack(Self::heap(this)), callback);
        } else {
            Stack::base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_4bdae(
                Heap::stack(Self::heap(this)),
                ThreadId::Current().ToInteger(),
                callback,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWithStackMarker_Lambda_Lambda_77_6078a(
        this: *mut Self,
        callback: LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoinAll_Lambda<vector_1f53>>,
    ) {
        if Self::is_main_thread(this) {
            Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_13e33(Heap::stack(Self::heap(this)), callback);
        } else {
            Stack::base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_8fb98(
                Heap::stack(Self::heap(this)),
                ThreadId::Current().ToInteger(),
                callback,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWithStackMarker_Lambda_Lambda_77_69f29(
        this: *mut Self,
        callback: LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoinAll_Lambda<vector_1b15>>,
    ) {
        if Self::is_main_thread(this) {
            Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_43c6a(Heap::stack(Self::heap(this)), callback);
        } else {
            Stack::base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_8a197(
                Heap::stack(Self::heap(this)),
                ThreadId::Current().ToInteger(),
                callback,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWithStackMarker_Lambda_Lambda_77_9fb49(
        this: *mut Self,
        callback: LocalHeap_ExecuteWhileParked_Lambda<
            ParkingThread_ParkedJoinAll_Lambda<vector_unique_ptr_InfiniteLooperThread>,
        >,
    ) {
        if Self::is_main_thread(this) {
            Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_ab49d(Heap::stack(Self::heap(this)), callback);
        } else {
            Stack::base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_7e5f6(
                Heap::stack(Self::heap(this)),
                ThreadId::Current().ToInteger(),
                callback,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWithStackMarker_Lambda_Lambda_77_67350(
        this: *mut Self,
        callback: LocalHeap_ExecuteWhileParked_Lambda<
            TestWithHeapInternals_GarbageCollectionWithLocalHeap_Test_TestBody_Lambda,
        >,
    ) {
        if Self::is_main_thread(this) {
            Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_155d4(Heap::stack(Self::heap(this)), callback);
        } else {
            Stack::base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_68443(
                Heap::stack(Self::heap(this)),
                ThreadId::Current().ToInteger(),
                callback,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWithStackMarker_Lambda_Lambda_77_c743a(
        this: *mut Self,
        callback: LocalHeap_ExecuteWhileParked_Lambda<ConcurrentBlackAllocationThread_Run_Lambda>,
    ) {
        if Self::is_main_thread(this) {
            Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_b8dfe(Heap::stack(Self::heap(this)), callback);
        } else {
            Stack::base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_9b528(
                Heap::stack(Self::heap(this)),
                ThreadId::Current().ToInteger(),
                callback,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWithStackMarker_Lambda_Lambda_77_3e453(
        this: *mut Self,
        callback: LocalHeap_ExecuteWhileParked_Lambda<LocalHandlesThread_Run_Lambda>,
    ) {
        if Self::is_main_thread(this) {
            Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_94cdf(Heap::stack(Self::heap(this)), callback);
        } else {
            Stack::base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_a6a7e(
                Heap::stack(Self::heap(this)),
                ThreadId::Current().ToInteger(),
                callback,
            );
        }
    }

    /// Execute the callback while the local heap is parked. All threads must
    /// always park via these methods, not directly with `ParkedScope`.
    /// The callback must be a callable object, expecting either no parameters or a
    /// const ParkedScope&, which serves as a witness for parking. The first
    /// variant checks if we are on the main thread or not. Use the other two
    /// variants if this already known.
    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_5700b(
        this: *mut Self,
        callback: ParkingThread_ParkedJoinAll_Lambda<vector_1f53>,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_6078a(
            this,
            LocalHeap_ExecuteWhileParked_Lambda::<ParkingThread_ParkedJoinAll_Lambda<vector_1f53>> {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_f161a(
        this: *mut Self,
        callback: ParkingThread_ParkedJoinAll_Lambda<vector_1b15>,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_69f29(
            this,
            LocalHeap_ExecuteWhileParked_Lambda::<ParkingThread_ParkedJoinAll_Lambda<vector_1b15>> {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_9ea5c(
        this: *mut Self,
        callback: ParkingThread_ParkedJoinAll_Lambda<vector_unique_ptr_InfiniteLooperThread>,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_9fb49(
            this,
            LocalHeap_ExecuteWhileParked_Lambda::<
                ParkingThread_ParkedJoinAll_Lambda<vector_unique_ptr_InfiniteLooperThread>,
            > {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_7a520(
        this: *mut Self,
        callback: ConcurrentBlackAllocationThread_Run_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_c743a(
            this,
            LocalHeap_ExecuteWhileParked_Lambda::<ConcurrentBlackAllocationThread_Run_Lambda> { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_00beb(
        this: *mut Self,
        callback: TestWithHeapInternals_GarbageCollectionWithLocalHeap_Test_TestBody_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_67350(
            this,
            LocalHeap_ExecuteWhileParked_Lambda::<
                TestWithHeapInternals_GarbageCollectionWithLocalHeap_Test_TestBody_Lambda,
            > {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_f2bfd(
        this: *mut Self,
        callback: LocalHandlesThread_Run_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_3e453(
            this,
            LocalHeap_ExecuteWhileParked_Lambda::<LocalHandlesThread_Run_Lambda> { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_1c0a9(
        this: *mut Self,
        callback: PersistentHandlesThread_Run_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_fa9c4(
            this,
            LocalHeap_ExecuteWhileParked_Lambda::<PersistentHandlesThread_Run_Lambda> { this_: this, callback },
        );
    }
}

impl LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoinAll_Lambda<vector_1f53>> {
    #[inline]
    pub unsafe fn internal_call_4d45d(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_3bd4d((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteWhileParked_Lambda<ConcurrentBlackAllocationThread_Run_Lambda> {
    #[inline]
    pub unsafe fn internal_call_f8eda(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_65372((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteWhileParked_Lambda<TestWithHeapInternals_GarbageCollectionWithLocalHeap_Test_TestBody_Lambda> {
    #[inline]
    pub unsafe fn internal_call_b6073(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_59_81ac3::<
            TestWithHeapInternals_GarbageCollectionWithLocalHeap_Test_TestBody_Lambda,
        >((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteWhileParked_Lambda<LocalHandlesThread_Run_Lambda> {
    #[inline]
    pub unsafe fn internal_call_9daf9(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_5728f((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteWhileParked_Lambda<PersistentHandlesThread_Run_Lambda> {
    #[inline]
    pub unsafe fn internal_call_44823(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_aa0e3((*this).this_, (*this).callback);
    }
}

impl LocalHeap {
    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_736b4(
        this: *mut Self,
        callback: IsolateTest_CrashKeyCallbacksWorkerThread_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_24267(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
                IsolateTest_CrashKeyCallbacksWorkerThread_Test_TestBody_Lambda,
            > {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_d190d(
        this: *mut Self,
        callback: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_03faf(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
                ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_TestBody_Lambda,
            > {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_0687f(
        this: *mut Self,
        callback: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_335,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_a9f3a(Heap::stack(Self::heap(this)), LocalHeap_ExecuteMainThreadWhileParked_Lambda::<ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_335> { this_: this, callback });
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_0947c(
        this: *mut Self,
        callback: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_339,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_86207(Heap::stack(Self::heap(this)), LocalHeap_ExecuteMainThreadWhileParked_Lambda::<ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_339> { this_: this, callback });
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_d79a7(
        this: *mut Self,
        callback: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_ee804(Heap::stack(Self::heap(this)), LocalHeap_ExecuteMainThreadWhileParked_Lambda::<ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_TestBody_Lambda> { this_: this, callback });
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_e8aee(
        this: *mut Self,
        callback: HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_0dde8(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
                HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_TestBody_Lambda,
            > {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_78a51(
        this: *mut Self,
        callback: SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_1e547(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
                SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_TestBody_Lambda,
            > {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_8b91e(
        this: *mut Self,
        callback: SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_506f7(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
                SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_TestBody_Lambda,
            > {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_55ab5(
        this: *mut Self,
        callback: SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_813e3(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
                SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_TestBody_Lambda,
            > {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_ba570(
        this: *mut Self,
        callback: SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_21539(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
                SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_TestBody_Lambda,
            > {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_b6bbe(
        this: *mut Self,
        callback: SharedHeapTest_SharedCollectionWithOneClient_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_3a550(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
                SharedHeapTest_SharedCollectionWithOneClient_Test_TestBody_Lambda,
            > {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_8a7a5(
        this: *mut Self,
        callback: SharedHeapTest_SharedCollectionWithMultipleClients_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_3c6f4(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
                SharedHeapTest_SharedCollectionWithMultipleClients_Test_TestBody_Lambda,
            > {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_0dca7(
        this: *mut Self,
        callback: ConcurrentThread_Run_Lambda<StateWithHandle>,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_2fd94(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<ConcurrentThread_Run_Lambda<StateWithHandle>> {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_ef5e4(
        this: *mut Self,
        callback: ConcurrentThread_Run_Lambda<StateWithRawPointer>,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_ca19f(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<ConcurrentThread_Run_Lambda<StateWithRawPointer>> {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_aedd9(
        this: *mut Self,
        callback: SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_b7ae7(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
                SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_TestBody_Lambda,
            > {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_a50a2(
        this: *mut Self,
        callback: SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_423c0(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
                SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_TestBody_Lambda,
            > {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_6ac59(
        this: *mut Self,
        callback: IsolateParkOnDisposeWrapper_dtor_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_86ed2(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<IsolateParkOnDisposeWrapper_dtor_Lambda> {
                this_: this,
                callback,
            },
        );
    }
}

impl LocalHeap_ExecuteMainThreadWhileParked_Lambda<IsolateTest_CrashKeyCallbacksWorkerThread_Test_TestBody_Lambda> {
    #[inline]
    pub unsafe fn internal_call_e6bf8(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_5c390((*this).this_, (*this).callback);
    }
}

impl
    LocalHeap_ExecuteMainThreadWhileParked_Lambda<
        ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_TestBody_Lambda,
    >
{
    #[inline]
    pub unsafe fn internal_call_5fdd5(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_6e043((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteMainThreadWhileParked_Lambda<ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_335> {
    #[inline]
    pub unsafe fn internal_call_95816(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_59_81ac3::<ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_335>((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteMainThreadWhileParked_Lambda<ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_339> {
    #[inline]
    pub unsafe fn internal_call_6b8de(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_0c3cf((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteMainThreadWhileParked_Lambda<ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_TestBody_Lambda> {
    #[inline]
    pub unsafe fn internal_call_53d2c(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_e7e57((*this).this_, (*this).callback);
    }
}

impl
    LocalHeap_ExecuteMainThreadWhileParked_Lambda<
        HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_TestBody_Lambda,
    >
{
    #[inline]
    pub unsafe fn internal_call_88ceb(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_a093d((*this).this_, (*this).callback);
    }
}

impl
    LocalHeap_ExecuteMainThreadWhileParked_Lambda<
        SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_TestBody_Lambda,
    >
{
    #[inline]
    pub unsafe fn internal_call_b3930(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_d56b8((*this).this_, (*this).callback);
    }
}

impl
    LocalHeap_ExecuteMainThreadWhileParked_Lambda<
        SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_TestBody_Lambda,
    >
{
    #[inline]
    pub unsafe fn internal_call_4ce64(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_45b10((*this).this_, (*this).callback);
    }
}

impl
    LocalHeap_ExecuteMainThreadWhileParked_Lambda<
        SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_TestBody_Lambda,
    >
{
    #[inline]
    pub unsafe fn internal_call_276a1(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_c4e66((*this).this_, (*this).callback);
    }
}

impl
    LocalHeap_ExecuteMainThreadWhileParked_Lambda<
        SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_TestBody_Lambda,
    >
{
    #[inline]
    pub unsafe fn internal_call_c23bf(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_ed0bf((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteMainThreadWhileParked_Lambda<SharedHeapTest_SharedCollectionWithOneClient_Test_TestBody_Lambda> {
    #[inline]
    pub unsafe fn internal_call_075a5(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_7a0ad((*this).this_, (*this).callback);
    }
}

impl
    LocalHeap_ExecuteMainThreadWhileParked_Lambda<
        SharedHeapTest_SharedCollectionWithMultipleClients_Test_TestBody_Lambda,
    >
{
    #[inline]
    pub unsafe fn internal_call_04e26(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_ef12f((*this).this_, (*this).callback);
    }
}

impl
    LocalHeap_ExecuteMainThreadWhileParked_Lambda<
        SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_TestBody_Lambda,
    >
{
    #[inline]
    pub unsafe fn internal_call_ba6a3(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_8f1b8((*this).this_, (*this).callback);
    }
}

impl
    LocalHeap_ExecuteMainThreadWhileParked_Lambda<
        SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_TestBody_Lambda,
    >
{
    #[inline]
    pub unsafe fn internal_call_8670e(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_a322c((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteMainThreadWhileParked_Lambda<IsolateParkOnDisposeWrapper_dtor_Lambda> {
    #[inline]
    pub unsafe fn internal_call_9d83c(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_9b6be((*this).this_, (*this).callback);
    }
}
