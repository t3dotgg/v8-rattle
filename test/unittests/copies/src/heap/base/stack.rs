// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/stack.h

use crate::lib::__tree::{__tree_iterator_50e4, __tree_node_cc8f};
use crate::lib::__utility::pair::{
    __Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, __Cr_pair_i32_Lambda_ptr_4c677, __Cr_pair_i32_Lambda_ptr_54fa1,
    __Cr_pair_i32_Lambda_ptr_5a888, __Cr_pair_i32_Lambda_ptr_a5b87, __Cr_pair_i32_Lambda_ptr_cabd9,
    __Cr_pair_i32_Lambda_ptr_cfd65, __Cr_pair_i32_Lambda_ptr_d3a69,
};
use crate::lib::__vector::vector::{vector_1b15, vector_1f53, vector_unique_ptr_InfiniteLooperThread};
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_i32_Segment};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::heap::base::stack::{Stack, Stack_Segment};
use crate::src::heap::local_heap::{LocalHeap_ExecuteMainThreadWhileParked_Lambda, LocalHeap_ExecuteWhileParked_Lambda};
use crate::src::heap::parked_scope::ParkingThread_ParkedJoinAll_Lambda;
use crate::test_::unittests::api::isolate_unittest::IsolateTest_CrashKeyCallbacksWorkerThread_Test_TestBody_Lambda;
use crate::test_::unittests::heap::concurrent_allocation_unittest::{
    ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_TestBody_Lambda,
    ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_335,
    ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_339,
    ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_TestBody_Lambda,
    ConcurrentBlackAllocationThread_Run_Lambda,
};
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::MarkingVerifierTest_VerifyMarking_Lambda;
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

impl Stack {
    /// Push callee-saved registers to the stack, set the stack marker to the
    /// current stack top and invoke the callback.
    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_ef517(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<PersistentHandlesThread_Run_Lambda>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_2cf31),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_13e33(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoinAll_Lambda<vector_1f53>>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_3dd8b),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_43c6a(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoinAll_Lambda<vector_1b15>>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_a9e69),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_ab49d(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<
            ParkingThread_ParkedJoinAll_Lambda<vector_unique_ptr_InfiniteLooperThread>,
        >,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_9a7e5),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_155d4(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<
            TestWithHeapInternals_GarbageCollectionWithLocalHeap_Test_TestBody_Lambda,
        >,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_006d6),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_b8dfe(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<ConcurrentBlackAllocationThread_Run_Lambda>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_30c31),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_94cdf(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<LocalHandlesThread_Run_Lambda>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_ab2b5),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_86207(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteMainThreadWhileParked_Lambda<ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_339>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_0acdb),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_ca19f(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteMainThreadWhileParked_Lambda<ConcurrentThread_Run_Lambda<StateWithRawPointer>>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_60f96),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_3c6f4(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteMainThreadWhileParked_Lambda<
            SharedHeapTest_SharedCollectionWithMultipleClients_Test_TestBody_Lambda,
        >,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_65ac2),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_3a550(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteMainThreadWhileParked_Lambda<
            SharedHeapTest_SharedCollectionWithOneClient_Test_TestBody_Lambda,
        >,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_bd30e),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_24267(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteMainThreadWhileParked_Lambda<
            IsolateTest_CrashKeyCallbacksWorkerThread_Test_TestBody_Lambda,
        >,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_3cac9),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_0dde8(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteMainThreadWhileParked_Lambda<
            HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_TestBody_Lambda,
        >,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_d8fcb),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_b7ae7(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteMainThreadWhileParked_Lambda<
            SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_TestBody_Lambda,
        >,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_3ed4e),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_813e3(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteMainThreadWhileParked_Lambda<
            SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_TestBody_Lambda,
        >,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_742ad),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_86ed2(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteMainThreadWhileParked_Lambda<IsolateParkOnDisposeWrapper_dtor_Lambda>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_7f554),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_2fd94(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteMainThreadWhileParked_Lambda<ConcurrentThread_Run_Lambda<StateWithHandle>>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_709c4),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_21539(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteMainThreadWhileParked_Lambda<
            SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_TestBody_Lambda,
        >,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_ffbe2),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_423c0(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteMainThreadWhileParked_Lambda<
            SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_TestBody_Lambda,
        >,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_8355f),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_03faf(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteMainThreadWhileParked_Lambda<
            ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_TestBody_Lambda,
        >,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_855c2),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_1e547(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteMainThreadWhileParked_Lambda<
            SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_TestBody_Lambda,
        >,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_23891),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_ee804(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteMainThreadWhileParked_Lambda<ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_TestBody_Lambda>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_d61db),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_506f7(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteMainThreadWhileParked_Lambda<
            SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_TestBody_Lambda,
        >,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_07afa),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_a9f3a(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteMainThreadWhileParked_Lambda<ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_335>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_856e8),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_2b9ab(
        this: *mut Self,
        mut callback: MarkingVerifierTest_VerifyMarking_Lambda,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_503ec),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_4bdae(
        this: *mut Self,
        thread: i32,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<PersistentHandlesThread_Run_Lambda>,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_d3a69::__Cr_new_T_T_155_a811d(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_f4f05),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_8fb98(
        this: *mut Self,
        thread: i32,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoinAll_Lambda<vector_1f53>>,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_a5b87::__Cr_new_T_T_155_a811d(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_f70a7),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_8a197(
        this: *mut Self,
        thread: i32,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoinAll_Lambda<vector_1b15>>,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_4c677::__Cr_new_T_T_155_a811d(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_78ab6),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_7e5f6(
        this: *mut Self,
        thread: i32,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<
            ParkingThread_ParkedJoinAll_Lambda<vector_unique_ptr_InfiniteLooperThread>,
        >,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_54fa1::__Cr_new_T_T_155_a811d(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_2f585),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_68443(
        this: *mut Self,
        thread: i32,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<
            TestWithHeapInternals_GarbageCollectionWithLocalHeap_Test_TestBody_Lambda,
        >,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_cabd9::__Cr_new_T_T_155_a811d(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_dcea1),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_9b528(
        this: *mut Self,
        thread: i32,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<ConcurrentBlackAllocationThread_Run_Lambda>,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_cfd65::__Cr_new_T_T_155_a811d(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_1e499),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_a6a7e(
        this: *mut Self,
        thread: i32,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<LocalHandlesThread_Run_Lambda>,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_5a888::__Cr_new_T_T_155_a811d(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_1b0bf),
        );
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_2cf31(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut LocalHeap_ExecuteWhileParked_Lambda<PersistentHandlesThread_Run_Lambda>;
        LocalHeap_ExecuteWhileParked_Lambda::<PersistentHandlesThread_Run_Lambda>::internal_call_44823(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_3dd8b(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback =
            argument as *mut LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoinAll_Lambda<vector_1f53>>;
        LocalHeap_ExecuteWhileParked_Lambda::<ParkingThread_ParkedJoinAll_Lambda<vector_1f53>>::internal_call_4d45d(
            callback,
        );
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_a9e69(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback =
            argument as *mut LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoinAll_Lambda<vector_1b15>>;
        LocalHeap_ExecuteWhileParked_Lambda::<ParkingThread_ParkedJoinAll_Lambda<vector_1b15>>::internal_call_c4b33(
            callback,
        );
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_9a7e5(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument
            as *mut LocalHeap_ExecuteWhileParked_Lambda<
                ParkingThread_ParkedJoinAll_Lambda<vector_unique_ptr_InfiniteLooperThread>,
            >;
        LocalHeap_ExecuteWhileParked_Lambda::<ParkingThread_ParkedJoinAll_Lambda<vector_unique_ptr_InfiniteLooperThread>>::internal_call_c4b33(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_006d6(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument
            as *mut LocalHeap_ExecuteWhileParked_Lambda<
                TestWithHeapInternals_GarbageCollectionWithLocalHeap_Test_TestBody_Lambda,
            >;
        LocalHeap_ExecuteWhileParked_Lambda::<TestWithHeapInternals_GarbageCollectionWithLocalHeap_Test_TestBody_Lambda>::internal_call_b6073(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_30c31(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut LocalHeap_ExecuteWhileParked_Lambda<ConcurrentBlackAllocationThread_Run_Lambda>;
        LocalHeap_ExecuteWhileParked_Lambda::<ConcurrentBlackAllocationThread_Run_Lambda>::internal_call_f8eda(
            callback,
        );
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_ab2b5(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut LocalHeap_ExecuteWhileParked_Lambda<LocalHandlesThread_Run_Lambda>;
        LocalHeap_ExecuteWhileParked_Lambda::<LocalHandlesThread_Run_Lambda>::internal_call_9daf9(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_0acdb(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_339>;
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_339>::internal_call_6b8de(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_60f96(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument
            as *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<ConcurrentThread_Run_Lambda<StateWithRawPointer>>;
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<ConcurrentThread_Run_Lambda<StateWithRawPointer>>::internal_call_a7025(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_65ac2(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument
            as *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<
                SharedHeapTest_SharedCollectionWithMultipleClients_Test_TestBody_Lambda,
            >;
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
            SharedHeapTest_SharedCollectionWithMultipleClients_Test_TestBody_Lambda,
        >::internal_call_04e26(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_bd30e(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument
            as *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<
                SharedHeapTest_SharedCollectionWithOneClient_Test_TestBody_Lambda,
            >;
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
            SharedHeapTest_SharedCollectionWithOneClient_Test_TestBody_Lambda,
        >::internal_call_075a5(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_3cac9(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument
            as *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<
                IsolateTest_CrashKeyCallbacksWorkerThread_Test_TestBody_Lambda,
            >;
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<IsolateTest_CrashKeyCallbacksWorkerThread_Test_TestBody_Lambda>::internal_call_e6bf8(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_d8fcb(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument
            as *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<
                HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_TestBody_Lambda,
            >;
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
            HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_TestBody_Lambda,
        >::internal_call_88ceb(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_3ed4e(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument
            as *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<
                SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_TestBody_Lambda,
            >;
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
            SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_TestBody_Lambda,
        >::internal_call_ba6a3(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_742ad(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument
            as *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<
                SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_TestBody_Lambda,
            >;
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
            SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_TestBody_Lambda,
        >::internal_call_276a1(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_7f554(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback =
            argument as *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<IsolateParkOnDisposeWrapper_dtor_Lambda>;
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<IsolateParkOnDisposeWrapper_dtor_Lambda>::internal_call_9d83c(
            callback,
        );
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_709c4(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument
            as *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<ConcurrentThread_Run_Lambda<StateWithHandle>>;
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<ConcurrentThread_Run_Lambda<StateWithHandle>>::internal_call_a7025(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_ffbe2(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument
            as *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<
                SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_TestBody_Lambda,
            >;
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
            SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_TestBody_Lambda,
        >::internal_call_c23bf(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_8355f(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument
            as *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<
                SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_TestBody_Lambda,
            >;
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
            SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_TestBody_Lambda,
        >::internal_call_8670e(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_855c2(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument
            as *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<
                ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_TestBody_Lambda,
            >;
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
            ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_TestBody_Lambda,
        >::internal_call_5fdd5(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_23891(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument
            as *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<
                SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_TestBody_Lambda,
            >;
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
            SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_TestBody_Lambda,
        >::internal_call_b3930(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_d61db(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_TestBody_Lambda>;
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_TestBody_Lambda>::internal_call_53d2c(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_07afa(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument
            as *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<
                SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_TestBody_Lambda,
            >;
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
            SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_TestBody_Lambda,
        >::internal_call_4ce64(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_856e8(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_335>;
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_335>::internal_call_95816(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_503ec(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut MarkingVerifierTest_VerifyMarking_Lambda;
        MarkingVerifierTest_VerifyMarking_Lambda::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_f70a7(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_a5b87);
        let thread = __Cr_get_T_610_8d36b::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoinAll_Lambda<vector_1f53>>,
        >(&raw mut parts);
        let callback = __Cr_get_T_610_04e97::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoinAll_Lambda<vector_1f53>>,
        >(&raw mut parts);
        let background_stacks = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::__Cr_find_i32_ref_11059(background_stacks, thread);
            if __Cr_op_ne_T_T_c0603::<i32, Stack_Segment, __tree_node_cc8f>(
                it,
                map_i32_Segment::end::<__tree_node_cc8f>(background_stacks),
            ) {
                previous_segment =
                    (*__map_iterator::<__tree_iterator_50e4>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment = Stack_Segment::new_void_ptr(
                crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr(),
                stack_end,
            );
            crate::src::base::platform::platform::Stack::ValidateStackSegment(
                segment.start,
                segment.top,
                (*stack).check_for_tls_,
            );
            *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = segment;
        }
        LocalHeap_ExecuteWhileParked_Lambda::<ParkingThread_ParkedJoinAll_Lambda<vector_1f53>>::internal_call_4d45d(
            *callback,
        );
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::__Cr_erase_i32_ref_3a83e(background_stacks, thread);
            }
        }
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_1e499(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_cfd65);
        let thread = __Cr_get_T_610_8d36b::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<ConcurrentBlackAllocationThread_Run_Lambda>,
        >(&raw mut parts);
        let callback = __Cr_get_T_610_04e97::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<ConcurrentBlackAllocationThread_Run_Lambda>,
        >(&raw mut parts);
        let background_stacks = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::__Cr_find_i32_ref_11059(background_stacks, thread);
            if __Cr_op_ne_T_T_c0603::<i32, Stack_Segment, __tree_node_cc8f>(
                it,
                map_i32_Segment::end::<__tree_node_cc8f>(background_stacks),
            ) {
                previous_segment =
                    (*__map_iterator::<__tree_iterator_50e4>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment = Stack_Segment::new_void_ptr(
                crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr(),
                stack_end,
            );
            crate::src::base::platform::platform::Stack::ValidateStackSegment(
                segment.start,
                segment.top,
                (*stack).check_for_tls_,
            );
            *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = segment;
        }
        LocalHeap_ExecuteWhileParked_Lambda::<ConcurrentBlackAllocationThread_Run_Lambda>::internal_call_f8eda(
            *callback,
        );
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::__Cr_erase_i32_ref_3a83e(background_stacks, thread);
            }
        }
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_2f585(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_54fa1);
        let thread = __Cr_get_T_610_8d36b::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<
                ParkingThread_ParkedJoinAll_Lambda<vector_unique_ptr_InfiniteLooperThread>,
            >,
        >(&raw mut parts);
        let callback = __Cr_get_T_610_04e97::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<
                ParkingThread_ParkedJoinAll_Lambda<vector_unique_ptr_InfiniteLooperThread>,
            >,
        >(&raw mut parts);
        let background_stacks = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::__Cr_find_i32_ref_11059(background_stacks, thread);
            if __Cr_op_ne_T_T_c0603::<i32, Stack_Segment, __tree_node_cc8f>(
                it,
                map_i32_Segment::end::<__tree_node_cc8f>(background_stacks),
            ) {
                previous_segment =
                    (*__map_iterator::<__tree_iterator_50e4>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment = Stack_Segment::new_void_ptr(
                crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr(),
                stack_end,
            );
            crate::src::base::platform::platform::Stack::ValidateStackSegment(
                segment.start,
                segment.top,
                (*stack).check_for_tls_,
            );
            *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = segment;
        }
        LocalHeap_ExecuteWhileParked_Lambda::<ParkingThread_ParkedJoinAll_Lambda<vector_unique_ptr_InfiniteLooperThread>>::internal_call_c4b33(*callback);
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::__Cr_erase_i32_ref_3a83e(background_stacks, thread);
            }
        }
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_78ab6(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_4c677);
        let thread = __Cr_get_T_610_8d36b::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoinAll_Lambda<vector_1b15>>,
        >(&raw mut parts);
        let callback = __Cr_get_T_610_04e97::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoinAll_Lambda<vector_1b15>>,
        >(&raw mut parts);
        let background_stacks = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::__Cr_find_i32_ref_11059(background_stacks, thread);
            if __Cr_op_ne_T_T_c0603::<i32, Stack_Segment, __tree_node_cc8f>(
                it,
                map_i32_Segment::end::<__tree_node_cc8f>(background_stacks),
            ) {
                previous_segment =
                    (*__map_iterator::<__tree_iterator_50e4>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment = Stack_Segment::new_void_ptr(
                crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr(),
                stack_end,
            );
            crate::src::base::platform::platform::Stack::ValidateStackSegment(
                segment.start,
                segment.top,
                (*stack).check_for_tls_,
            );
            *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = segment;
        }
        LocalHeap_ExecuteWhileParked_Lambda::<ParkingThread_ParkedJoinAll_Lambda<vector_1b15>>::internal_call_c4b33(
            *callback,
        );
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::__Cr_erase_i32_ref_3a83e(background_stacks, thread);
            }
        }
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_f4f05(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_d3a69);
        let thread = __Cr_get_T_610_8d36b::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<PersistentHandlesThread_Run_Lambda>,
        >(&raw mut parts);
        let callback = __Cr_get_T_610_04e97::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<PersistentHandlesThread_Run_Lambda>,
        >(&raw mut parts);
        let background_stacks = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::__Cr_find_i32_ref_11059(background_stacks, thread);
            if __Cr_op_ne_T_T_c0603::<i32, Stack_Segment, __tree_node_cc8f>(
                it,
                map_i32_Segment::end::<__tree_node_cc8f>(background_stacks),
            ) {
                previous_segment =
                    (*__map_iterator::<__tree_iterator_50e4>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment = Stack_Segment::new_void_ptr(
                crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr(),
                stack_end,
            );
            crate::src::base::platform::platform::Stack::ValidateStackSegment(
                segment.start,
                segment.top,
                (*stack).check_for_tls_,
            );
            *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = segment;
        }
        LocalHeap_ExecuteWhileParked_Lambda::<PersistentHandlesThread_Run_Lambda>::internal_call_44823(*callback);
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::__Cr_erase_i32_ref_3a83e(background_stacks, thread);
            }
        }
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_1b0bf(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_5a888);
        let thread = __Cr_get_T_610_8d36b::<i32, *mut LocalHeap_ExecuteWhileParked_Lambda<LocalHandlesThread_Run_Lambda>>(
            &raw mut parts,
        );
        let callback = __Cr_get_T_610_04e97::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<LocalHandlesThread_Run_Lambda>,
        >(&raw mut parts);
        let background_stacks = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::__Cr_find_i32_ref_11059(background_stacks, thread);
            if __Cr_op_ne_T_T_c0603::<i32, Stack_Segment, __tree_node_cc8f>(
                it,
                map_i32_Segment::end::<__tree_node_cc8f>(background_stacks),
            ) {
                previous_segment =
                    (*__map_iterator::<__tree_iterator_50e4>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment = Stack_Segment::new_void_ptr(
                crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr(),
                stack_end,
            );
            crate::src::base::platform::platform::Stack::ValidateStackSegment(
                segment.start,
                segment.top,
                (*stack).check_for_tls_,
            );
            *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = segment;
        }
        LocalHeap_ExecuteWhileParked_Lambda::<LocalHandlesThread_Run_Lambda>::internal_call_9daf9(*callback);
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::__Cr_erase_i32_ref_3a83e(background_stacks, thread);
            }
        }
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_dcea1(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_cabd9);
        let thread = __Cr_get_T_610_8d36b::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<
                TestWithHeapInternals_GarbageCollectionWithLocalHeap_Test_TestBody_Lambda,
            >,
        >(&raw mut parts);
        let callback = __Cr_get_T_610_04e97::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<
                TestWithHeapInternals_GarbageCollectionWithLocalHeap_Test_TestBody_Lambda,
            >,
        >(&raw mut parts);
        let background_stacks = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::__Cr_find_i32_ref_11059(background_stacks, thread);
            if __Cr_op_ne_T_T_c0603::<i32, Stack_Segment, __tree_node_cc8f>(
                it,
                map_i32_Segment::end::<__tree_node_cc8f>(background_stacks),
            ) {
                previous_segment =
                    (*__map_iterator::<__tree_iterator_50e4>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment = Stack_Segment::new_void_ptr(
                crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr(),
                stack_end,
            );
            crate::src::base::platform::platform::Stack::ValidateStackSegment(
                segment.start,
                segment.top,
                (*stack).check_for_tls_,
            );
            *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = segment;
        }
        LocalHeap_ExecuteWhileParked_Lambda::<TestWithHeapInternals_GarbageCollectionWithLocalHeap_Test_TestBody_Lambda>::internal_call_b6073(*callback);
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::__Cr_erase_i32_ref_3a83e(background_stacks, thread);
            }
        }
    }
}
