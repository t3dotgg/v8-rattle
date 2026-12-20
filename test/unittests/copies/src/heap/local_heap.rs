// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/local-heap-inl.h, src/heap/local-heap.h

use crate::src::base::thread_id::ThreadId;
use crate::src::handles::handles::{Handle_InternalizedString, Handle_JSArray, Handle_JSObject};
use crate::src::heap::base::stack::Stack;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::ParkedScope;
use crate::test_::unittests::api::isolate_unittest::IsolateTest_CrashKeyCallbacksWorkerThread_Test_TestBody_Lambda;
use crate::test_::unittests::copies::src::heap::parked_scope::{
    ParkingThread_ParkedJoinAll_2bcb_Lambda, ParkingThread_ParkedJoinAll_4106_Lambda,
    ParkingThread_ParkedJoinAll_8d18_Lambda,
};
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

impl LocalHeap {
    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_3bd4d(
        this: *mut Self,
        callback: ParkingThread_ParkedJoinAll_4106_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        ParkingThread_ParkedJoinAll_4106_Lambda::call(&raw const callback, &raw const parked);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_6ee46(
        this: *mut Self,
        callback: ParkingThread_ParkedJoinAll_8d18_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        ParkingThread_ParkedJoinAll_8d18_Lambda::call(&raw const callback, &raw const parked);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_51aae(
        this: *mut Self,
        callback: ParkingThread_ParkedJoinAll_2bcb_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        ParkingThread_ParkedJoinAll_2bcb_Lambda::call(&raw const callback, &raw const parked);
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
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_ab5d2(
        this: *mut Self,
        callback: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_335,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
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
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_190bc(
        this: *mut Self,
        callback: TestWithHeapInternals_GarbageCollectionWithLocalHeap_Test_TestBody_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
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
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_711a0(
        this: *mut Self,
        callback: ConcurrentThread_StateWithHandle_Run_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        ConcurrentThread_StateWithHandle_Run_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_9d7ba(
        this: *mut Self,
        callback: ConcurrentThread_StateWithRawPointer_Run_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        ConcurrentThread_StateWithRawPointer_Run_Lambda::call(&raw const callback);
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
        callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_14a78,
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
        callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_1af33,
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
        callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_874e6,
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
        callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_3700d,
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
        callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_16247,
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
        callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_b13ff,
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
        callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_27e1b,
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

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_5700b(
        this: *mut Self,
        callback: ParkingThread_ParkedJoinAll_4106_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_6078a(
            this,
            internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_1af33 { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_f161a(
        this: *mut Self,
        callback: ParkingThread_ParkedJoinAll_8d18_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_69f29(
            this,
            internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_874e6 { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_9ea5c(
        this: *mut Self,
        callback: ParkingThread_ParkedJoinAll_2bcb_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_9fb49(
            this,
            internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_3700d { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_7a520(
        this: *mut Self,
        callback: ConcurrentBlackAllocationThread_Run_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_c743a(
            this,
            internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_b13ff { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_00beb(
        this: *mut Self,
        callback: TestWithHeapInternals_GarbageCollectionWithLocalHeap_Test_TestBody_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_67350(
            this,
            internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_16247 { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_f2bfd(
        this: *mut Self,
        callback: LocalHandlesThread_Run_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_3e453(
            this,
            internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_27e1b { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_1c0a9(
        this: *mut Self,
        callback: PersistentHandlesThread_Run_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_fa9c4(
            this,
            internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_14a78 { this_: this, callback },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_14a78 {
    pub this_: *mut LocalHeap,
    pub callback: PersistentHandlesThread_Run_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_16247 {
    pub this_: *mut LocalHeap,
    pub callback: TestWithHeapInternals_GarbageCollectionWithLocalHeap_Test_TestBody_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_1af33 {
    pub this_: *mut LocalHeap,
    pub callback: ParkingThread_ParkedJoinAll_4106_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_874e6 {
    pub this_: *mut LocalHeap,
    pub callback: ParkingThread_ParkedJoinAll_8d18_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_27e1b {
    pub this_: *mut LocalHeap,
    pub callback: LocalHandlesThread_Run_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_3700d {
    pub this_: *mut LocalHeap,
    pub callback: ParkingThread_ParkedJoinAll_2bcb_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_b13ff {
    pub this_: *mut LocalHeap,
    pub callback: ConcurrentBlackAllocationThread_Run_Lambda,
}

impl internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_1af33 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_3bd4d((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_874e6 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_6ee46((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_3700d {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_51aae((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_b13ff {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_65372((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_16247 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_190bc((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_27e1b {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_5728f((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_14a78 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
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
            internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_393ed { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_d190d(
        this: *mut Self,
        callback: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_03faf(
            Heap::stack(Self::heap(this)),
            internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_aa28c { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_0687f(
        this: *mut Self,
        callback: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_335,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_a9f3a(
            Heap::stack(Self::heap(this)),
            internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_eaed0 { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_0947c(
        this: *mut Self,
        callback: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_339,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_86207(
            Heap::stack(Self::heap(this)),
            internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_e1fd5 { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_d79a7(
        this: *mut Self,
        callback: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_ee804(
            Heap::stack(Self::heap(this)),
            internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_22203 { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_e8aee(
        this: *mut Self,
        callback: HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_0dde8(
            Heap::stack(Self::heap(this)),
            internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_abec7 { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_78a51(
        this: *mut Self,
        callback: SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_1e547(
            Heap::stack(Self::heap(this)),
            internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_5a84f { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_8b91e(
        this: *mut Self,
        callback: SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_506f7(
            Heap::stack(Self::heap(this)),
            internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_406ec { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_55ab5(
        this: *mut Self,
        callback: SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_813e3(
            Heap::stack(Self::heap(this)),
            internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_f112d { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_ba570(
        this: *mut Self,
        callback: SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_21539(
            Heap::stack(Self::heap(this)),
            internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_915f8 { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_b6bbe(
        this: *mut Self,
        callback: SharedHeapTest_SharedCollectionWithOneClient_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_3a550(
            Heap::stack(Self::heap(this)),
            internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_f4a37 { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_8a7a5(
        this: *mut Self,
        callback: SharedHeapTest_SharedCollectionWithMultipleClients_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_3c6f4(
            Heap::stack(Self::heap(this)),
            internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_31451 { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_0dca7(
        this: *mut Self,
        callback: ConcurrentThread_StateWithHandle_Run_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_2fd94(
            Heap::stack(Self::heap(this)),
            internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_fc8f9 { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_ef5e4(
        this: *mut Self,
        callback: ConcurrentThread_StateWithRawPointer_Run_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_ca19f(
            Heap::stack(Self::heap(this)),
            internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_4b066 { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_aedd9(
        this: *mut Self,
        callback: SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_b7ae7(
            Heap::stack(Self::heap(this)),
            internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_cbd8d { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_a50a2(
        this: *mut Self,
        callback: SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_TestBody_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_423c0(
            Heap::stack(Self::heap(this)),
            internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_217b8 { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_6ac59(
        this: *mut Self,
        callback: IsolateParkOnDisposeWrapper_dtor_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_86ed2(
            Heap::stack(Self::heap(this)),
            internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_b11be { this_: this, callback },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_b11be {
    pub this_: *mut LocalHeap,
    pub callback: IsolateParkOnDisposeWrapper_dtor_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_eaed0 {
    pub this_: *mut LocalHeap,
    pub callback: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_335,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_f4a37 {
    pub this_: *mut LocalHeap,
    pub callback: SharedHeapTest_SharedCollectionWithOneClient_Test_TestBody_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_abec7 {
    pub this_: *mut LocalHeap,
    pub callback: HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_TestBody_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_31451 {
    pub this_: *mut LocalHeap,
    pub callback: SharedHeapTest_SharedCollectionWithMultipleClients_Test_TestBody_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_fc8f9 {
    pub this_: *mut LocalHeap,
    pub callback: ConcurrentThread_StateWithHandle_Run_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_915f8 {
    pub this_: *mut LocalHeap,
    pub callback: SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_TestBody_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_393ed {
    pub this_: *mut LocalHeap,
    pub callback: IsolateTest_CrashKeyCallbacksWorkerThread_Test_TestBody_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_e1fd5 {
    pub this_: *mut LocalHeap,
    pub callback: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_217b8 {
    pub this_: *mut LocalHeap,
    pub callback: SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_TestBody_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_22203 {
    pub this_: *mut LocalHeap,
    pub callback: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_TestBody_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_406ec {
    pub this_: *mut LocalHeap,
    pub callback: SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_TestBody_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_f112d {
    pub this_: *mut LocalHeap,
    pub callback: SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_TestBody_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_aa28c {
    pub this_: *mut LocalHeap,
    pub callback:
        ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_TestBody_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_5a84f {
    pub this_: *mut LocalHeap,
    pub callback: SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_TestBody_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_cbd8d {
    pub this_: *mut LocalHeap,
    pub callback: SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_TestBody_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_4b066 {
    pub this_: *mut LocalHeap,
    pub callback: ConcurrentThread_StateWithRawPointer_Run_Lambda,
}

impl internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_393ed {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_5c390((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_aa28c {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_6e043((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_eaed0 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_ab5d2((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_e1fd5 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_0c3cf((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_22203 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_e7e57((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_abec7 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_a093d((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_5a84f {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_d56b8((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_406ec {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_45b10((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_f112d {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_c4e66((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_915f8 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_ed0bf((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_f4a37 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_7a0ad((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_31451 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_ef12f((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_4b066 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_9d7ba((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_fc8f9 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_711a0((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_cbd8d {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_8f1b8((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_217b8 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_a322c((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_b11be {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_9b6be((*this).this_, (*this).callback);
    }
}

impl LocalHeap {
    #[inline]
    pub unsafe fn NewPersistentHandle_InternalizedString_Handle(
        this: *mut Self,
        object: Handle_InternalizedString,
    ) -> Handle_InternalizedString {
        Self::NewPersistentHandle_InternalizedString(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_JSArray_Handle(this: *mut Self, object: Handle_JSArray) -> Handle_JSArray {
        Self::NewPersistentHandle_JSArray(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_JSObject_Handle(this: *mut Self, object: Handle_JSObject) -> Handle_JSObject {
        Self::NewPersistentHandle_JSObject(this, object.op_deref())
    }
}
