// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/stack.h

use crate::lib::map::{MapStackSegment, __map_iterator, ne};
use crate::lib::tree::{TreeIteratorStackSegment, TreeNodeStackSegment};
use crate::lib::utility::{
    PairI32ExecuteWhileParkedClosure, PairI32ExecuteWhileParkedClosure_14, PairI32ExecuteWhileParkedClosure_3,
    PairI32ExecuteWhileParkedClosure_4, PairI32ExecuteWhileParkedClosure_5, PairI32ExecuteWhileParkedClosure_6,
    PairI32ExecuteWhileParkedClosure_7,
};
use crate::lib::vector::{
    VectorIdentityMapOnClientThread, VectorInfiniteLooperThread, VectorTrustedToSharedTrustedPointerOnClient,
};
use crate::src::base::platform::platform;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::heap::base::stack::{Stack, StackSegment};
use crate::src::heap::local_heap::{ExecuteMainThreadWhileParkedClosure, ExecuteWhileParkedClosure};
use crate::src::heap::parked_scope::ParkedJoinAllClosure;
use crate::test_::unittests::api::isolate_unittest::IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure;
use crate::test_::unittests::heap::concurrent_allocation_unittest::{
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure,
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure,
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2,
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure,
    ConcurrentBlackAllocationThreadRunClosure,
};
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::VerifyMarkingClosure;
use crate::test_::unittests::heap::heap_allocator_unittest::HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure;
use crate::test_::unittests::heap::heap_unittest::TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure;
use crate::test_::unittests::heap::local_handles_unittest::LocalHandlesThreadRunClosure;
use crate::test_::unittests::heap::persistent_handles_unittest::PersistentHandlesThreadRunClosure;
use crate::test_::unittests::heap::shared_heap_unittest::{
    ConcurrentThreadRunClosure, SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure,
    SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure,
    SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure, StateWithHandle, StateWithRawPointer,
};
use crate::test_::unittests::strings::shared_strings_unittest::{
    IsolateParkOnDisposeWrapperClosure, SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure,
};

impl Stack {
    /// Push callee-saved registers to the stack, set the stack marker to the
    /// current stack top and invoke the callback.
    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_while_parked_closure_2(
        this: *mut Self,
        mut callback: ExecuteWhileParkedClosure<PersistentHandlesThreadRunClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_while_parked_closure_2),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_while_parked_closure_17(
        this: *mut Self,
        mut callback: ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorTrustedToSharedTrustedPointerOnClient>>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_while_parked_closure_17),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_while_parked_closure_16(
        this: *mut Self,
        mut callback: ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorIdentityMapOnClientThread>>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_while_parked_closure_16),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_while_parked_closure_15(
        this: *mut Self,
        mut callback: ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorInfiniteLooperThread>>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_while_parked_closure_15),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_while_parked_closure_11(
        this: *mut Self,
        mut callback: ExecuteWhileParkedClosure<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_while_parked_closure_11),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_while_parked_closure_8(
        this: *mut Self,
        mut callback: ExecuteWhileParkedClosure<ConcurrentBlackAllocationThreadRunClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_while_parked_closure_8),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_while_parked_closure_4(
        this: *mut Self,
        mut callback: ExecuteWhileParkedClosure<LocalHandlesThreadRunClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_while_parked_closure_4),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_24(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<
            ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure,
        >,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_24),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_12(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithRawPointer>>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_12),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_14(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<
            SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure,
        >,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_14),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_9(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<
            SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure,
        >,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_9),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_5(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_5),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_13(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<
            HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure,
        >,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_13),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_16(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<
            SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure,
        >,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_16),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_20(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<
            SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure,
        >,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_20),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_6(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<IsolateParkOnDisposeWrapperClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_6),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_10(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithHandle>>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_10),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_15(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<
            SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure,
        >,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_15),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_23(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<
            SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure,
        >,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_23),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_21(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<
            ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure,
        >,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_21),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_18(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<
            SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure,
        >,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_18),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_26(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_26),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_19(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<
            SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure,
        >,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_19),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_25(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_25),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_verify_marking_closure(this: *mut Self, mut callback: VerifyMarkingClosure) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_verify_marking_closure),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback_execute_while_parked_closure_2(
        this: *mut Self,
        thread: i32,
        mut callback: ExecuteWhileParkedClosure<PersistentHandlesThreadRunClosure>,
    ) {
        let mut info = PairI32ExecuteWhileParkedClosure_6::with_u1(thread, &raw mut callback);
        Self::trampoline_callback_helper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_2),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback_execute_while_parked_closure_17(
        this: *mut Self,
        thread: i32,
        mut callback: ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorTrustedToSharedTrustedPointerOnClient>>,
    ) {
        let mut info = PairI32ExecuteWhileParkedClosure::with_u1(thread, &raw mut callback);
        Self::trampoline_callback_helper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_17),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback_execute_while_parked_closure_16(
        this: *mut Self,
        thread: i32,
        mut callback: ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorIdentityMapOnClientThread>>,
    ) {
        let mut info = PairI32ExecuteWhileParkedClosure_5::with_u1(thread, &raw mut callback);
        Self::trampoline_callback_helper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_16),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback_execute_while_parked_closure_15(
        this: *mut Self,
        thread: i32,
        mut callback: ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorInfiniteLooperThread>>,
    ) {
        let mut info = PairI32ExecuteWhileParkedClosure_4::with_u1(thread, &raw mut callback);
        Self::trampoline_callback_helper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_15),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback_execute_while_parked_closure_11(
        this: *mut Self,
        thread: i32,
        mut callback: ExecuteWhileParkedClosure<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>,
    ) {
        let mut info = PairI32ExecuteWhileParkedClosure_14::with_u1(thread, &raw mut callback);
        Self::trampoline_callback_helper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_11),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback_execute_while_parked_closure_8(
        this: *mut Self,
        thread: i32,
        mut callback: ExecuteWhileParkedClosure<ConcurrentBlackAllocationThreadRunClosure>,
    ) {
        let mut info = PairI32ExecuteWhileParkedClosure_3::with_u1(thread, &raw mut callback);
        Self::trampoline_callback_helper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_8),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback_execute_while_parked_closure_4(
        this: *mut Self,
        thread: i32,
        mut callback: ExecuteWhileParkedClosure<LocalHandlesThreadRunClosure>,
    ) {
        let mut info = PairI32ExecuteWhileParkedClosure_7::with_u1(thread, &raw mut callback);
        Self::trampoline_callback_helper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_4),
        );
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_while_parked_closure_2(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteWhileParkedClosure<PersistentHandlesThreadRunClosure>;
        ExecuteWhileParkedClosure::<PersistentHandlesThreadRunClosure>::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_while_parked_closure_17(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument
            as *mut ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorTrustedToSharedTrustedPointerOnClient>>;
        ExecuteWhileParkedClosure::<ParkedJoinAllClosure<VectorTrustedToSharedTrustedPointerOnClient>>::call_2(
            callback,
        );
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_while_parked_closure_16(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback =
            argument as *mut ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorIdentityMapOnClientThread>>;
        ExecuteWhileParkedClosure::<ParkedJoinAllClosure<VectorIdentityMapOnClientThread>>::call_2(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_while_parked_closure_15(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorInfiniteLooperThread>>;
        ExecuteWhileParkedClosure::<ParkedJoinAllClosure<VectorInfiniteLooperThread>>::call_2(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_while_parked_closure_11(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument
            as *mut ExecuteWhileParkedClosure<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>;
        ExecuteWhileParkedClosure::<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>::call_test_body_closure(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_while_parked_closure_8(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteWhileParkedClosure<ConcurrentBlackAllocationThreadRunClosure>;
        ExecuteWhileParkedClosure::<ConcurrentBlackAllocationThreadRunClosure>::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_while_parked_closure_4(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteWhileParkedClosure<LocalHandlesThreadRunClosure>;
        ExecuteWhileParkedClosure::<LocalHandlesThreadRunClosure>::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_24(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure>;
        ExecuteMainThreadWhileParkedClosure::<
            ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure,
        >::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_12(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback =
            argument as *mut ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithRawPointer>>;
        ExecuteMainThreadWhileParkedClosure::<ConcurrentThreadRunClosure<StateWithRawPointer>>::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_14(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument
            as *mut ExecuteMainThreadWhileParkedClosure<
                SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure,
            >;
        ExecuteMainThreadWhileParkedClosure::<SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure>::call_2(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_9(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument
            as *mut ExecuteMainThreadWhileParkedClosure<SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure>;
        ExecuteMainThreadWhileParkedClosure::<SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure>::call(
            callback,
        );
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_5(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument
            as *mut ExecuteMainThreadWhileParkedClosure<IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure>;
        ExecuteMainThreadWhileParkedClosure::<IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure>::call(
            callback,
        );
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_13(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument
            as *mut ExecuteMainThreadWhileParkedClosure<
                HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure,
            >;
        ExecuteMainThreadWhileParkedClosure::<HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure>::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_16(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument
            as *mut ExecuteMainThreadWhileParkedClosure<
                SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure,
            >;
        ExecuteMainThreadWhileParkedClosure::<SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure>::call_2(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_20(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument
            as *mut ExecuteMainThreadWhileParkedClosure<
                SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure,
            >;
        ExecuteMainThreadWhileParkedClosure::<
            SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure,
        >::call_2(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_6(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteMainThreadWhileParkedClosure<IsolateParkOnDisposeWrapperClosure>;
        ExecuteMainThreadWhileParkedClosure::<IsolateParkOnDisposeWrapperClosure>::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_10(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback =
            argument as *mut ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithHandle>>;
        ExecuteMainThreadWhileParkedClosure::<ConcurrentThreadRunClosure<StateWithHandle>>::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_15(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument
            as *mut ExecuteMainThreadWhileParkedClosure<
                SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure,
            >;
        ExecuteMainThreadWhileParkedClosure::<SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure>::call_2(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_23(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument
            as *mut ExecuteMainThreadWhileParkedClosure<
                SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure,
            >;
        ExecuteMainThreadWhileParkedClosure::<
            SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure,
        >::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_21(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument
            as *mut ExecuteMainThreadWhileParkedClosure<
                ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure,
            >;
        ExecuteMainThreadWhileParkedClosure::<
            ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure,
        >::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_18(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument
            as *mut ExecuteMainThreadWhileParkedClosure<
                SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure,
            >;
        ExecuteMainThreadWhileParkedClosure::<SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure>::call_2(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_26(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure>;
        ExecuteMainThreadWhileParkedClosure::<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure>::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_19(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument
            as *mut ExecuteMainThreadWhileParkedClosure<
                SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure,
            >;
        ExecuteMainThreadWhileParkedClosure::<SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure>::call_2(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_25(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2>;
        ExecuteMainThreadWhileParkedClosure::<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2>::call_test_body_closure(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_verify_marking_closure(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut VerifyMarkingClosure;
        VerifyMarkingClosure::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_17(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let PairI32ExecuteWhileParkedClosure { first: thread, second: callback } =
            *(argument as *mut PairI32ExecuteWhileParkedClosure);
        let background_stacks = &raw mut (*stack).background_stacks;
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            let it = MapStackSegment::find(background_stacks, &raw const thread);
            if ne::<i32, StackSegment, TreeNodeStackSegment>(it, MapStackSegment::end(background_stacks)) {
                previous_segment = (*__map_iterator::<TreeIteratorStackSegment>::arrow(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, (*stack).check_for_tls);
            *MapStackSegment::index_4(background_stacks, &raw const thread) = segment;
        }
        ExecuteWhileParkedClosure::<ParkedJoinAllClosure<VectorTrustedToSharedTrustedPointerOnClient>>::call_2(
            callback,
        );
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            if !previous_segment.top.is_null() {
                *MapStackSegment::index_4(background_stacks, &raw const thread) = previous_segment;
            } else {
                MapStackSegment::erase_k(background_stacks, &raw const thread);
            }
        }
    }

    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_8(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let PairI32ExecuteWhileParkedClosure_3 { first: thread, second: callback } =
            *(argument as *mut PairI32ExecuteWhileParkedClosure_3);
        let background_stacks = &raw mut (*stack).background_stacks;
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            let it = MapStackSegment::find(background_stacks, &raw const thread);
            if ne::<i32, StackSegment, TreeNodeStackSegment>(it, MapStackSegment::end(background_stacks)) {
                previous_segment = (*__map_iterator::<TreeIteratorStackSegment>::arrow(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, (*stack).check_for_tls);
            *MapStackSegment::index_4(background_stacks, &raw const thread) = segment;
        }
        ExecuteWhileParkedClosure::<ConcurrentBlackAllocationThreadRunClosure>::call(callback);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            if !previous_segment.top.is_null() {
                *MapStackSegment::index_4(background_stacks, &raw const thread) = previous_segment;
            } else {
                MapStackSegment::erase_k(background_stacks, &raw const thread);
            }
        }
    }

    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_15(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let PairI32ExecuteWhileParkedClosure_4 { first: thread, second: callback } =
            *(argument as *mut PairI32ExecuteWhileParkedClosure_4);
        let background_stacks = &raw mut (*stack).background_stacks;
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            let it = MapStackSegment::find(background_stacks, &raw const thread);
            if ne::<i32, StackSegment, TreeNodeStackSegment>(it, MapStackSegment::end(background_stacks)) {
                previous_segment = (*__map_iterator::<TreeIteratorStackSegment>::arrow(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, (*stack).check_for_tls);
            *MapStackSegment::index_4(background_stacks, &raw const thread) = segment;
        }
        ExecuteWhileParkedClosure::<ParkedJoinAllClosure<VectorInfiniteLooperThread>>::call_2(callback);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            if !previous_segment.top.is_null() {
                *MapStackSegment::index_4(background_stacks, &raw const thread) = previous_segment;
            } else {
                MapStackSegment::erase_k(background_stacks, &raw const thread);
            }
        }
    }

    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_16(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let PairI32ExecuteWhileParkedClosure_5 { first: thread, second: callback } =
            *(argument as *mut PairI32ExecuteWhileParkedClosure_5);
        let background_stacks = &raw mut (*stack).background_stacks;
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            let it = MapStackSegment::find(background_stacks, &raw const thread);
            if ne::<i32, StackSegment, TreeNodeStackSegment>(it, MapStackSegment::end(background_stacks)) {
                previous_segment = (*__map_iterator::<TreeIteratorStackSegment>::arrow(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, (*stack).check_for_tls);
            *MapStackSegment::index_4(background_stacks, &raw const thread) = segment;
        }
        ExecuteWhileParkedClosure::<ParkedJoinAllClosure<VectorIdentityMapOnClientThread>>::call_2(callback);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            if !previous_segment.top.is_null() {
                *MapStackSegment::index_4(background_stacks, &raw const thread) = previous_segment;
            } else {
                MapStackSegment::erase_k(background_stacks, &raw const thread);
            }
        }
    }

    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_2(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let PairI32ExecuteWhileParkedClosure_6 { first: thread, second: callback } =
            *(argument as *mut PairI32ExecuteWhileParkedClosure_6);
        let background_stacks = &raw mut (*stack).background_stacks;
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            let it = MapStackSegment::find(background_stacks, &raw const thread);
            if ne::<i32, StackSegment, TreeNodeStackSegment>(it, MapStackSegment::end(background_stacks)) {
                previous_segment = (*__map_iterator::<TreeIteratorStackSegment>::arrow(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, (*stack).check_for_tls);
            *MapStackSegment::index_4(background_stacks, &raw const thread) = segment;
        }
        ExecuteWhileParkedClosure::<PersistentHandlesThreadRunClosure>::call(callback);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            if !previous_segment.top.is_null() {
                *MapStackSegment::index_4(background_stacks, &raw const thread) = previous_segment;
            } else {
                MapStackSegment::erase_k(background_stacks, &raw const thread);
            }
        }
    }

    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_4(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let PairI32ExecuteWhileParkedClosure_7 { first: thread, second: callback } =
            *(argument as *mut PairI32ExecuteWhileParkedClosure_7);
        let background_stacks = &raw mut (*stack).background_stacks;
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            let it = MapStackSegment::find(background_stacks, &raw const thread);
            if ne::<i32, StackSegment, TreeNodeStackSegment>(it, MapStackSegment::end(background_stacks)) {
                previous_segment = (*__map_iterator::<TreeIteratorStackSegment>::arrow(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, (*stack).check_for_tls);
            *MapStackSegment::index_4(background_stacks, &raw const thread) = segment;
        }
        ExecuteWhileParkedClosure::<LocalHandlesThreadRunClosure>::call(callback);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            if !previous_segment.top.is_null() {
                *MapStackSegment::index_4(background_stacks, &raw const thread) = previous_segment;
            } else {
                MapStackSegment::erase_k(background_stacks, &raw const thread);
            }
        }
    }

    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_11(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let PairI32ExecuteWhileParkedClosure_14 { first: thread, second: callback } =
            *(argument as *mut PairI32ExecuteWhileParkedClosure_14);
        let background_stacks = &raw mut (*stack).background_stacks;
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            let it = MapStackSegment::find(background_stacks, &raw const thread);
            if ne::<i32, StackSegment, TreeNodeStackSegment>(it, MapStackSegment::end(background_stacks)) {
                previous_segment = (*__map_iterator::<TreeIteratorStackSegment>::arrow(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, (*stack).check_for_tls);
            *MapStackSegment::index_4(background_stacks, &raw const thread) = segment;
        }
        ExecuteWhileParkedClosure::<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>::call_test_body_closure(callback);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            if !previous_segment.top.is_null() {
                *MapStackSegment::index_4(background_stacks, &raw const thread) = previous_segment;
            } else {
                MapStackSegment::erase_k(background_stacks, &raw const thread);
            }
        }
    }
}
