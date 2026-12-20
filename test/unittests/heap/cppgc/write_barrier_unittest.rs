// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/write-barrier-unittest.cc

use crate::include::cppgc::heap;
use crate::include::cppgc::allocation::{
    AllocationDispatcher, CanContainMixins, ConstructWithObject, New, make_garbage_collected, make_garbage_collected_2,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::heap::HeapMarkingType;
use crate::include::cppgc::heap_consistency::HeapConsistency;
use crate::include::cppgc::internal::pointer_policies::DijkstraWriteBarrierPolicy;
use crate::include::cppgc::internal::write_barrier::{WriteBarrier, WriteBarrierParams, WriteBarrierType};
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::sentinel_pointer::SENTINEL_POINTER;
use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitBase};
use crate::include::cppgc::visitor::Visitor;
use crate::lib::algorithm::{find_void, find_wrap_iter};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    UniquePtrNoWriteBarrierTestBailoutWhenMarkingIsOffTest,
    UniquePtrNoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest, UniquePtrWriteBarrierTestBailoutIfMarkedTest,
    UniquePtrWriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest,
    UniquePtrWriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest,
    UniquePtrWriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest,
    UniquePtrWriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest,
    UniquePtrWriteBarrierTestEnableDisableIncrementalMarkingTest,
    UniquePtrWriteBarrierTestMemberCopySentinelValueNoBarrierTest,
    UniquePtrWriteBarrierTestMemberInitializingStoreNoBarrierTest,
    UniquePtrWriteBarrierTestMemberReferenceAssignMemberTest,
    UniquePtrWriteBarrierTestMemberSetSentinelValueNoBarrierTest,
    UniquePtrWriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest,
    UniquePtrWriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest,
    UniquePtrWriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest,
    UniquePtrWriteBarrierTestTriggersWhenMarkingIsOnTest,
    UniquePtrWriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest, allocator, default_delete, make_unique,
    make_unique_8, shared_ptr, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorHeapObjectHeader, vector};
use crate::opaque::StrongMemberTag;
use crate::src::heap::base::worklist::WorklistLocal;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, IsForcedGC, MarkingConfig};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marker::{Marker, MarkerBase};
use crate::src::heap::cppgc_internal::marking_state::{BasicMarkingState, MarkingStateBase, MutatorMarkingState};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_no_write_barrier_test, get_type_id_write_barrier_test,
};
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::test_::unittests::heap::cppgc::tests::{TestWithHeap, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_ptr_ptr,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScope {
    pub marker: *mut MarkerBase,
}

impl IncrementalMarkingScope {
    #[inline]
    pub unsafe fn new(marker: *mut MarkerBase) -> Self { Self { marker } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MarkerBase::finish_marking((*this).marker, Self::INCREMENTAL_CONFIG.stack_state);
    }

    pub const INCREMENTAL_CONFIG: MarkingConfig = MarkingConfig {
        collection_type: CollectionType::Major,
        stack_state: EmbedderStackState::NoHeapPointers,
        marking_type: HeapMarkingType::Incremental,
        is_forced_gc: IsForcedGC::NotForced,
    };
}

impl rt::Destroy for IncrementalMarkingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncrementalMarkingScope) { IncrementalMarkingScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectWriteBarrierFires {
    pub base: IncrementalMarkingScope,
    pub marking_worklist: *mut WorklistLocal<TraceDescriptor, 512>,
    pub write_barrier_worklist: *mut WorklistLocal<*mut HeapObjectHeader, 64>,
    pub retrace_marked_objects_worklist: *mut WorklistLocal<*mut HeapObjectHeader, 16>,
    pub objects: vector<*mut rt::c_void, allocator<*mut rt::c_void>>,
    pub headers: vector<*mut HeapObjectHeader, allocator<*mut HeapObjectHeader>>,
}

impl ExpectWriteBarrierFires {
    #[inline]
    pub unsafe fn construct(this: *mut Self, marker: *mut MarkerBase, objects: initializer_list<*mut rt::c_void>) {
        *(this as *mut IncrementalMarkingScope) = IncrementalMarkingScope::new(marker);
        (*this).marking_worklist = MarkingStateBase::marking_worklist(MarkerBase::mutator_marking_state_for_testing(
            marker,
        ) as *mut MarkingStateBase);
        (*this).write_barrier_worklist = BasicMarkingState::write_barrier_worklist(
            MarkerBase::mutator_marking_state_for_testing(marker) as *mut BasicMarkingState,
        );
        (*this).retrace_marked_objects_worklist =
            MutatorMarkingState::retrace_marked_objects_worklist(MarkerBase::mutator_marking_state_for_testing(marker));
        (*this).objects = vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::from_initializer_list(objects);
        (*this).headers = vector::<*mut HeapObjectHeader, allocator<*mut HeapObjectHeader>>::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        WorklistLocal::<TraceDescriptor, 512>::is_global_empty((*this).marking_worklist)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                        58,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marking_worklist_.IsGlobalEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        WorklistLocal::<*mut HeapObjectHeader, 64>::is_global_empty((*this).write_barrier_worklist)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                        59,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"write_barrier_worklist_.IsGlobalEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        for object in rt::values(objects.begin(), objects.end()) {
            vector::<*mut HeapObjectHeader, allocator<*mut HeapObjectHeader>>::push_back_move(
                &raw mut (*this).headers,
                HeapObjectHeader::from_object_mut(object),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                            { AccessMode::NonAtomic as u8 },
                        >(*vector::<
                            *mut HeapObjectHeader,
                            allocator<*mut HeapObjectHeader>,
                        >::back_mut(
                            &raw mut (*this).headers
                        ))),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                            62,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"headers_.back()->IsMarked()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        {
            let mut item = rt::room!(TraceDescriptor);
            while WorklistLocal::<TraceDescriptor, 512>::pop((*this).marking_worklist, &raw mut item) {
                let pos = find_wrap_iter::<*mut *mut rt::c_void, *const rt::c_void>(
                    vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::begin_mut(&raw mut (*this).objects),
                    vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::end_mut(&raw mut (*this).objects),
                    &raw const item.base_object_payload,
                );
                if !eq_wrap_iter::<*mut rt::c_void>(
                    pos,
                    vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::end_mut(&raw mut (*this).objects),
                ) {
                    vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::erase_ptr(
                        &raw mut (*this).objects,
                        __wrap_iter::<*const *mut rt::c_void>::from_ptr(pos),
                    );
                }
            }
        }
        let mut item = std::ptr::null_mut::<HeapObjectHeader>();
        while WorklistLocal::<*mut HeapObjectHeader, 64>::pop((*this).write_barrier_worklist, &raw mut item) {
            let pos = find_void::<u8>(
                vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::begin_mut(&raw mut (*this).objects),
                vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::end_mut(&raw mut (*this).objects),
                &HeapObjectHeader::object_start(item),
            );
            if !eq_wrap_iter::<*mut rt::c_void>(
                pos,
                vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::end_mut(&raw mut (*this).objects),
            ) {
                vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::erase_ptr(
                    &raw mut (*this).objects,
                    __wrap_iter::<*const *mut rt::c_void>::from_ptr(pos),
                );
            }
        }
        let mut item = std::ptr::null_mut::<HeapObjectHeader>();
        while WorklistLocal::<*mut HeapObjectHeader, 16>::pop((*this).retrace_marked_objects_worklist, &raw mut item) {
            let pos = find_void::<u8>(
                vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::begin_mut(&raw mut (*this).objects),
                vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::end_mut(&raw mut (*this).objects),
                &HeapObjectHeader::object_start(item),
            );
            if !eq_wrap_iter::<*mut rt::c_void>(
                pos,
                vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::end_mut(&raw mut (*this).objects),
            ) {
                vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::erase_ptr(
                    &raw mut (*this).objects,
                    __wrap_iter::<*const *mut rt::c_void>::from_ptr(pos),
                );
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::empty(&raw const (*this).objects)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                        91,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"objects_.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        for header in rt::values(
            vector::<*mut HeapObjectHeader, allocator<*mut HeapObjectHeader>>::begin_mut(&raw mut (*this).headers).__i,
            vector::<*mut HeapObjectHeader, allocator<*mut HeapObjectHeader>>::end_mut(&raw mut (*this).headers).__i,
        ) {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                            { AccessMode::NonAtomic as u8 },
                        >(header)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                            93,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"header->IsMarked()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            HeapObjectHeader::unmark::<{ AccessMode::NonAtomic as u8 }>(header);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        WorklistLocal::<TraceDescriptor, 512>::is_global_empty((*this).marking_worklist)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                        96,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marking_worklist_.IsGlobalEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        WorklistLocal::<*mut HeapObjectHeader, 64>::is_global_empty((*this).write_barrier_worklist)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                        97,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"write_barrier_worklist_.IsGlobalEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        vector::<*mut HeapObjectHeader, allocator<*mut HeapObjectHeader>>::destroy(&raw mut (*this).headers);
        vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::destroy(&raw mut (*this).objects);
        IncrementalMarkingScope::destroy(this as *mut IncrementalMarkingScope);
    }
}

impl rt::Destroy for ExpectWriteBarrierFires {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectWriteBarrierFires) { ExpectWriteBarrierFires::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectNoWriteBarrierFires {
    pub base: IncrementalMarkingScope,
    pub marking_worklist: *mut WorklistLocal<TraceDescriptor, 512>,
    pub write_barrier_worklist: *mut WorklistLocal<*mut HeapObjectHeader, 64>,
    pub headers: VectorHeapObjectHeader,
}

impl ExpectNoWriteBarrierFires {
    #[inline]
    pub unsafe fn construct(this: *mut Self, marker: *mut MarkerBase, objects: initializer_list<*mut rt::c_void>) {
        *(this as *mut IncrementalMarkingScope) = IncrementalMarkingScope::new(marker);
        (*this).marking_worklist = MarkingStateBase::marking_worklist(MarkerBase::mutator_marking_state_for_testing(
            marker,
        ) as *mut MarkingStateBase);
        (*this).write_barrier_worklist = BasicMarkingState::write_barrier_worklist(
            MarkerBase::mutator_marking_state_for_testing(marker) as *mut BasicMarkingState,
        );
        (*this).headers = VectorHeapObjectHeader::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        WorklistLocal::<TraceDescriptor, 512>::is_global_empty((*this).marking_worklist)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                        119,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marking_worklist_.IsGlobalEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        WorklistLocal::<*mut HeapObjectHeader, 64>::is_global_empty((*this).write_barrier_worklist)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                        120,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"write_barrier_worklist_.IsGlobalEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        for object in rt::values(objects.begin(), objects.end()) {
            let header = HeapObjectHeader::from_object_mut(object);
            let a = HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(header);
            VectorHeapObjectHeader::emplace_back::<*mut HeapObjectHeader, bool, *mut *mut HeapObjectHeader, bool>(
                &raw mut (*this).headers,
                header,
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        WorklistLocal::<TraceDescriptor, 512>::is_global_empty((*this).marking_worklist)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                        128,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marking_worklist_.IsGlobalEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        WorklistLocal::<*mut HeapObjectHeader, 64>::is_global_empty((*this).write_barrier_worklist)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                        129,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"write_barrier_worklist_.IsGlobalEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        for pair in rt::each(
            VectorHeapObjectHeader::begin_mut(&raw mut (*this).headers).__i,
            VectorHeapObjectHeader::end_mut(&raw mut (*this).headers).__i,
        ) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"pair.second".as_ptr(),
                    c"pair.first->IsMarked()".as_ptr(),
                    &raw const (*pair).second,
                    &HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>((*pair).first),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            131,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        VectorHeapObjectHeader::destroy(&raw mut (*this).headers);
        IncrementalMarkingScope::destroy(this as *mut IncrementalMarkingScope);
    }
}

impl rt::Destroy for ExpectNoWriteBarrierFires {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectNoWriteBarrierFires) { ExpectNoWriteBarrierFires::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub next: BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            next: <BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            ),
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, next: *mut Self) {
        <BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(&raw mut (*this).next, next);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) { Visitor::trace::<Self>(v, &raw const (*this).next); }

    #[inline]
    pub unsafe fn is_marked(this: *const Self) -> bool {
        HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(HeapObjectHeader::from_object(
            this as *const rt::c_void,
        ))
    }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, next: *mut Self) {
        <BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(&raw mut (*this).next, next);
    }

    #[inline]
    pub unsafe fn next_ref(this: *mut Self) -> *mut BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy> {
        &raw mut (*this).next
    }
}

rt::forward!(GCed as New: new() -> Self = Self::new);
rt::forward!(GCed as ConstructWithObject<*mut GCed>: construct(this: *mut Self, next: *mut Self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest {
    pub base: TestWithHeap,
    pub internal_heap: *mut Heap,
    pub marker: *mut MarkerBase,
}

impl WriteBarrierTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = rt::table!(WRITE_BARRIER_TEST_VTABLE);
        (*this).internal_heap = Heap::from_mut(TestWithHeap::get_heap(this as *const TestWithHeap));
        {
            rt::temp!(t, shared_ptr<TestPlatform>);
            rt::temp!(t_2, unique_ptr<Marker, default_delete<Marker>>);
            let p = (*this).internal_heap;
            *t.p() = TestWithPlatform::get_platform_handle(&raw const (*this).base.base);
            *t_2.p() = make_unique_8::<HeapBase, *mut Platform, MarkingConfig, Marker>(
                p as *mut HeapBase,
                &raw mut (*(*t.live()).get()).base.base,
                IncrementalMarkingScope::INCREMENTAL_CONFIG,
            );
            let a = t_2.live();
            unique_ptr::<MarkerBase, default_delete<MarkerBase>>::assign::<Marker, default_delete<Marker>>(
                TestWithHeap::get_marker_ref(this as *mut TestWithHeap),
                a,
            );
        }
        (*this).marker = (*TestWithHeap::get_marker_ref(this as *mut TestWithHeap)).get();
        MarkerBase::start_marking((*this).marker);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WRITE_BARRIER_TEST_VTABLE);
        MarkerBase::clear_all_worklists_for_testing((*this).marker);
        unique_ptr::<MarkerBase, default_delete<MarkerBase>>::reset_ptr::<(), (), ()>(
            TestWithHeap::get_marker_ref(this as *mut TestWithHeap),
            std::ptr::null_mut::<MarkerBase>(),
        );
        TestWithHeap::destroy(this as *mut TestWithHeap);
    }

    #[inline]
    pub unsafe fn marker(this: *const Self) -> *mut MarkerBase { (*this).marker }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTest),
    pub delete: unsafe fn(*mut WriteBarrierTest),
    pub set_up: unsafe fn(*mut WriteBarrierTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTest),
    pub test_body: unsafe fn(*mut WriteBarrierTest),
    pub setup: unsafe fn(*mut WriteBarrierTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_VTABLE: rt::Const<(rt::VTable<WriteBarrierTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTestVtable {
        destroy: WriteBarrierTest::destroy,
        delete: |p0| unsafe {
            WriteBarrierTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoWriteBarrierTest {
    pub base: TestWithHeap,
}

impl NoWriteBarrierTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = rt::table!(NO_WRITE_BARRIER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoWriteBarrierTestVtable {
    pub destroy: unsafe fn(*mut NoWriteBarrierTest),
    pub delete: unsafe fn(*mut NoWriteBarrierTest),
    pub set_up: unsafe fn(*mut NoWriteBarrierTest),
    pub tear_down: unsafe fn(*mut NoWriteBarrierTest),
    pub test_body: unsafe fn(*mut NoWriteBarrierTest),
    pub setup: unsafe fn(*mut NoWriteBarrierTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NO_WRITE_BARRIER_TEST_VTABLE: rt::Const<(rt::VTable<NoWriteBarrierTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NoWriteBarrierTestVtable {
            destroy: NoWriteBarrierTest::destroy,
            delete: |p0| unsafe {
                NoWriteBarrierTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

// =============================================================================
// Basic support. ==============================================================
// =============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestEnableDisableIncrementalMarkingTest {
    pub base: WriteBarrierTest,
}

impl WriteBarrierTestEnableDisableIncrementalMarkingTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let _scope =
                rt::scoped(IncrementalMarkingScope::new(WriteBarrierTest::marker(this as *const WriteBarrierTest)));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(WriteBarrier::is_enabled()),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                            194,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"WriteBarrier::IsEnabled()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"EnableDisableIncrementalMarking".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                191,
            ))
            .0,
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                191,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                191,
            ),
            UniquePtrWriteBarrierTestEnableDisableIncrementalMarkingTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WriteBarrierTestEnableDisableIncrementalMarkingTest>,
                    UniquePtrWriteBarrierTestEnableDisableIncrementalMarkingTest,
                >(TestFactoryImpl::<
                    WriteBarrierTestEnableDisableIncrementalMarkingTest,
                >::new_write_barrier_test_enable_disable_incremental_marking_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTestEnableDisableIncrementalMarkingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WRITE_BARRIER_TEST_ENABLE_DISABLE_INCREMENTAL_MARKING_TEST_VTABLE);
        // =============================================================================
        // Basic support. ==============================================================
        // =============================================================================
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WriteBarrierTest::destroy(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestEnableDisableIncrementalMarkingTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestEnableDisableIncrementalMarkingTest),
    pub delete: unsafe fn(*mut WriteBarrierTestEnableDisableIncrementalMarkingTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestEnableDisableIncrementalMarkingTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestEnableDisableIncrementalMarkingTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestEnableDisableIncrementalMarkingTest),
    pub setup:
        unsafe fn(*mut WriteBarrierTestEnableDisableIncrementalMarkingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_ENABLE_DISABLE_INCREMENTAL_MARKING_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestEnableDisableIncrementalMarkingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTestEnableDisableIncrementalMarkingTestVtable {
        destroy: WriteBarrierTestEnableDisableIncrementalMarkingTest::destroy,
        delete: |p0| unsafe {
            WriteBarrierTestEnableDisableIncrementalMarkingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WriteBarrierTestEnableDisableIncrementalMarkingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestTriggersWhenMarkingIsOnTest {
    pub base: WriteBarrierTest,
}

impl WriteBarrierTestTriggersWhenMarkingIsOnTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object1 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        let object2 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        {
            rt::object!(
                scope = ExpectWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::of(&[object1 as *mut rt::c_void])
                )
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(GCed::is_marked(object1)),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                            203,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"object1->IsMarked()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            GCed::set_next(object2, object1);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(GCed::is_marked(object1)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                            205,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"object1->IsMarked()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static WRITE_BARRIER_TEST_TRIGGERS_WHEN_MARKING_IS_ON_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_triggers_when_marking_is_on_test_test_info() {
    *WRITE_BARRIER_TEST_TRIGGERS_WHEN_MARKING_IS_ON_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TriggersWhenMarkingIsOn".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 198)).0, get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), 198), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), 198), UniquePtrWriteBarrierTestTriggersWhenMarkingIsOnTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WriteBarrierTestTriggersWhenMarkingIsOnTest>, UniquePtrWriteBarrierTestTriggersWhenMarkingIsOnTest>(TestFactoryImpl::<WriteBarrierTestTriggersWhenMarkingIsOnTest>::new_write_barrier_test_triggers_when_marking_is_on_test())).0) as *mut TestFactoryBase)
    };
}

impl WriteBarrierTestTriggersWhenMarkingIsOnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) = rt::table!(WRITE_BARRIER_TEST_TRIGGERS_WHEN_MARKING_IS_ON_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WriteBarrierTest::destroy(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestTriggersWhenMarkingIsOnTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestTriggersWhenMarkingIsOnTest),
    pub delete: unsafe fn(*mut WriteBarrierTestTriggersWhenMarkingIsOnTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestTriggersWhenMarkingIsOnTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestTriggersWhenMarkingIsOnTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestTriggersWhenMarkingIsOnTest),
    pub setup: unsafe fn(*mut WriteBarrierTestTriggersWhenMarkingIsOnTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_TRIGGERS_WHEN_MARKING_IS_ON_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestTriggersWhenMarkingIsOnTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTestTriggersWhenMarkingIsOnTestVtable {
        destroy: WriteBarrierTestTriggersWhenMarkingIsOnTest::destroy,
        delete: |p0| unsafe {
            WriteBarrierTestTriggersWhenMarkingIsOnTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WriteBarrierTestTriggersWhenMarkingIsOnTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoWriteBarrierTestBailoutWhenMarkingIsOffTest {
    pub base: NoWriteBarrierTest,
}

impl NoWriteBarrierTestBailoutWhenMarkingIsOffTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object1 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        let object2 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(GCed::is_marked(object1)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                        212,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"object1->IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        GCed::set_next(object2, object1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(GCed::is_marked(object1)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                        214,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"object1->IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static NO_WRITE_BARRIER_TEST_BAILOUT_WHEN_MARKING_IS_OFF_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_no_write_barrier_test_bailout_when_marking_is_off_test_test_info() {
    *NO_WRITE_BARRIER_TEST_BAILOUT_WHEN_MARKING_IS_OFF_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"NoWriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BailoutWhenMarkingIsOff".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 209)).0, get_type_id_no_write_barrier_test(), SuiteApiResolver::<NoWriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), 209), SuiteApiResolver::<NoWriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), 209), UniquePtrNoWriteBarrierTestBailoutWhenMarkingIsOffTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<NoWriteBarrierTestBailoutWhenMarkingIsOffTest>, UniquePtrNoWriteBarrierTestBailoutWhenMarkingIsOffTest>(TestFactoryImpl::<NoWriteBarrierTestBailoutWhenMarkingIsOffTest>::new_no_write_barrier_test_bailout_when_marking_is_off_test())).0) as *mut TestFactoryBase)
    };
}

impl NoWriteBarrierTestBailoutWhenMarkingIsOffTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NoWriteBarrierTest::construct(this as *mut NoWriteBarrierTest);
        *(this as *mut *const rt::Table) = rt::table!(NO_WRITE_BARRIER_TEST_BAILOUT_WHEN_MARKING_IS_OFF_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NoWriteBarrierTest::destroy(this as *mut NoWriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoWriteBarrierTestBailoutWhenMarkingIsOffTestVtable {
    pub destroy: unsafe fn(*mut NoWriteBarrierTestBailoutWhenMarkingIsOffTest),
    pub delete: unsafe fn(*mut NoWriteBarrierTestBailoutWhenMarkingIsOffTest),
    pub set_up: unsafe fn(*mut NoWriteBarrierTestBailoutWhenMarkingIsOffTest),
    pub tear_down: unsafe fn(*mut NoWriteBarrierTestBailoutWhenMarkingIsOffTest),
    pub test_body: unsafe fn(*mut NoWriteBarrierTestBailoutWhenMarkingIsOffTest),
    pub setup: unsafe fn(*mut NoWriteBarrierTestBailoutWhenMarkingIsOffTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NO_WRITE_BARRIER_TEST_BAILOUT_WHEN_MARKING_IS_OFF_TEST_VTABLE: rt::Const<(
    rt::VTable<NoWriteBarrierTestBailoutWhenMarkingIsOffTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NoWriteBarrierTestBailoutWhenMarkingIsOffTestVtable {
        destroy: NoWriteBarrierTestBailoutWhenMarkingIsOffTest::destroy,
        delete: |p0| unsafe {
            NoWriteBarrierTestBailoutWhenMarkingIsOffTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NoWriteBarrierTestBailoutWhenMarkingIsOffTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestBailoutIfMarkedTest {
    pub base: WriteBarrierTest,
}

impl WriteBarrierTestBailoutIfMarkedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object1 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        let object2 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::try_mark_atomic(
                        HeapObjectHeader::from_object_mut(object1 as *mut rt::c_void)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                        220,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(object1).TryMarkAtomic()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::object!(
                scope = ExpectNoWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::of(&[object1 as *mut rt::c_void])
                )
            );
            GCed::set_next(object2, object1);
        }
    }
}

pub static WRITE_BARRIER_TEST_BAILOUT_IF_MARKED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_bailout_if_marked_test_test_info() {
    *WRITE_BARRIER_TEST_BAILOUT_IF_MARKED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BailoutIfMarked".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 217)).0, get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), 217), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), 217), UniquePtrWriteBarrierTestBailoutIfMarkedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WriteBarrierTestBailoutIfMarkedTest>, UniquePtrWriteBarrierTestBailoutIfMarkedTest>(TestFactoryImpl::<WriteBarrierTestBailoutIfMarkedTest>::new_write_barrier_test_bailout_if_marked_test())).0) as *mut TestFactoryBase)
    };
}

impl WriteBarrierTestBailoutIfMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) = rt::table!(WRITE_BARRIER_TEST_BAILOUT_IF_MARKED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WriteBarrierTest::destroy(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestBailoutIfMarkedTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestBailoutIfMarkedTest),
    pub delete: unsafe fn(*mut WriteBarrierTestBailoutIfMarkedTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestBailoutIfMarkedTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestBailoutIfMarkedTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestBailoutIfMarkedTest),
    pub setup: unsafe fn(*mut WriteBarrierTestBailoutIfMarkedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_BAILOUT_IF_MARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestBailoutIfMarkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTestBailoutIfMarkedTestVtable {
        destroy: WriteBarrierTestBailoutIfMarkedTest::destroy,
        delete: |p0| unsafe {
            WriteBarrierTestBailoutIfMarkedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WriteBarrierTestBailoutIfMarkedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestMemberInitializingStoreNoBarrierTest {
    pub base: WriteBarrierTest,
}

impl WriteBarrierTestMemberInitializingStoreNoBarrierTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut object1 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        {
            rt::object!(
                scope = ExpectNoWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::of(&[object1 as *mut rt::c_void])
                )
            );
            let object2 = make_garbage_collected_2::<*mut GCed, GCed, { CanContainMixins::No as i32 }>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                &raw mut object1,
            );
            let object2_header = HeapObjectHeader::from_object_mut(object2 as *mut rt::c_void);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                            { AccessMode::NonAtomic as u8 },
                        >(object2_header)),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                            233,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"object2_header.IsMarked()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static WRITE_BARRIER_TEST_MEMBER_INITIALIZING_STORE_NO_BARRIER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_member_initializing_store_no_barrier_test_test_info() {
    *WRITE_BARRIER_TEST_MEMBER_INITIALIZING_STORE_NO_BARRIER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MemberInitializingStoreNoBarrier".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                227,
            ))
            .0,
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                227,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                227,
            ),
            UniquePtrWriteBarrierTestMemberInitializingStoreNoBarrierTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WriteBarrierTestMemberInitializingStoreNoBarrierTest>,
                    UniquePtrWriteBarrierTestMemberInitializingStoreNoBarrierTest,
                >(TestFactoryImpl::<
                    WriteBarrierTestMemberInitializingStoreNoBarrierTest,
                >::new_write_barrier_test_member_initializing_store_no_barrier_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTestMemberInitializingStoreNoBarrierTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WRITE_BARRIER_TEST_MEMBER_INITIALIZING_STORE_NO_BARRIER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WriteBarrierTest::destroy(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestMemberInitializingStoreNoBarrierTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestMemberInitializingStoreNoBarrierTest),
    pub delete: unsafe fn(*mut WriteBarrierTestMemberInitializingStoreNoBarrierTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestMemberInitializingStoreNoBarrierTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestMemberInitializingStoreNoBarrierTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestMemberInitializingStoreNoBarrierTest),
    pub setup:
        unsafe fn(*mut WriteBarrierTestMemberInitializingStoreNoBarrierTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_MEMBER_INITIALIZING_STORE_NO_BARRIER_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestMemberInitializingStoreNoBarrierTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTestMemberInitializingStoreNoBarrierTestVtable {
        destroy: WriteBarrierTestMemberInitializingStoreNoBarrierTest::destroy,
        delete: |p0| unsafe {
            WriteBarrierTestMemberInitializingStoreNoBarrierTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WriteBarrierTestMemberInitializingStoreNoBarrierTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestMemberReferenceAssignMemberTest {
    pub base: WriteBarrierTest,
}

impl WriteBarrierTestMemberReferenceAssignMemberTest {
    pub unsafe fn test_body(this: *mut Self) {
        let obj = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        let ref_obj = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        let m2 = GCed::next_ref(ref_obj);
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, m3 = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(obj));
        {
            rt::object!(
                scope = ExpectWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::of(&[obj as *mut rt::c_void])
                )
            );
            <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign(m2, m3);
        }
    }
}

pub static WRITE_BARRIER_TEST_MEMBER_REFERENCE_ASSIGN_MEMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_member_reference_assign_member_test_test_info() {
    *WRITE_BARRIER_TEST_MEMBER_REFERENCE_ASSIGN_MEMBER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MemberReferenceAssignMember".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 237)).0, get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), 237), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), 237), UniquePtrWriteBarrierTestMemberReferenceAssignMemberTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WriteBarrierTestMemberReferenceAssignMemberTest>, UniquePtrWriteBarrierTestMemberReferenceAssignMemberTest>(TestFactoryImpl::<WriteBarrierTestMemberReferenceAssignMemberTest>::new_write_barrier_test_member_reference_assign_member_test())).0) as *mut TestFactoryBase)
    };
}

impl WriteBarrierTestMemberReferenceAssignMemberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) = rt::table!(WRITE_BARRIER_TEST_MEMBER_REFERENCE_ASSIGN_MEMBER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WriteBarrierTest::destroy(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestMemberReferenceAssignMemberTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestMemberReferenceAssignMemberTest),
    pub delete: unsafe fn(*mut WriteBarrierTestMemberReferenceAssignMemberTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestMemberReferenceAssignMemberTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestMemberReferenceAssignMemberTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestMemberReferenceAssignMemberTest),
    pub setup: unsafe fn(*mut WriteBarrierTestMemberReferenceAssignMemberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_MEMBER_REFERENCE_ASSIGN_MEMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestMemberReferenceAssignMemberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTestMemberReferenceAssignMemberTestVtable {
        destroy: WriteBarrierTestMemberReferenceAssignMemberTest::destroy,
        delete: |p0| unsafe {
            WriteBarrierTestMemberReferenceAssignMemberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WriteBarrierTestMemberReferenceAssignMemberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestMemberSetSentinelValueNoBarrierTest {
    pub base: WriteBarrierTest,
}

impl WriteBarrierTestMemberSetSentinelValueNoBarrierTest {
    pub unsafe fn test_body(this: *mut Self) {
        let obj = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        let m = GCed::next_ref(obj);
        {
            rt::object!(
                scope = ExpectNoWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::<*mut rt::c_void>::new()
                )
            );
            <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_sentinel_pointer(
                m,
                SENTINEL_POINTER,
            );
        }
    }
}

pub static WRITE_BARRIER_TEST_MEMBER_SET_SENTINEL_VALUE_NO_BARRIER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_member_set_sentinel_value_no_barrier_test_test_info() {
    *WRITE_BARRIER_TEST_MEMBER_SET_SENTINEL_VALUE_NO_BARRIER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MemberSetSentinelValueNoBarrier".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                248,
            ))
            .0,
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                248,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                248,
            ),
            UniquePtrWriteBarrierTestMemberSetSentinelValueNoBarrierTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WriteBarrierTestMemberSetSentinelValueNoBarrierTest>,
                    UniquePtrWriteBarrierTestMemberSetSentinelValueNoBarrierTest,
                >(TestFactoryImpl::<
                    WriteBarrierTestMemberSetSentinelValueNoBarrierTest,
                >::new_write_barrier_test_member_set_sentinel_value_no_barrier_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTestMemberSetSentinelValueNoBarrierTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WRITE_BARRIER_TEST_MEMBER_SET_SENTINEL_VALUE_NO_BARRIER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WriteBarrierTest::destroy(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestMemberSetSentinelValueNoBarrierTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestMemberSetSentinelValueNoBarrierTest),
    pub delete: unsafe fn(*mut WriteBarrierTestMemberSetSentinelValueNoBarrierTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestMemberSetSentinelValueNoBarrierTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestMemberSetSentinelValueNoBarrierTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestMemberSetSentinelValueNoBarrierTest),
    pub setup:
        unsafe fn(*mut WriteBarrierTestMemberSetSentinelValueNoBarrierTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_MEMBER_SET_SENTINEL_VALUE_NO_BARRIER_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestMemberSetSentinelValueNoBarrierTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTestMemberSetSentinelValueNoBarrierTestVtable {
        destroy: WriteBarrierTestMemberSetSentinelValueNoBarrierTest::destroy,
        delete: |p0| unsafe {
            WriteBarrierTestMemberSetSentinelValueNoBarrierTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WriteBarrierTestMemberSetSentinelValueNoBarrierTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestMemberCopySentinelValueNoBarrierTest {
    pub base: WriteBarrierTest,
}

impl WriteBarrierTestMemberCopySentinelValueNoBarrierTest {
    pub unsafe fn test_body(this: *mut Self) {
        let obj1 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        let m1 = GCed::next_ref(obj1);
        <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_sentinel_pointer(m1, SENTINEL_POINTER);
        {
            rt::object!(
                scope = ExpectNoWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::<*mut rt::c_void>::new()
                )
            );
            let obj2 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            );
            <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign(GCed::next_ref(obj2), m1);
        }
    }
}

pub static WRITE_BARRIER_TEST_MEMBER_COPY_SENTINEL_VALUE_NO_BARRIER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_member_copy_sentinel_value_no_barrier_test_test_info() {
    *WRITE_BARRIER_TEST_MEMBER_COPY_SENTINEL_VALUE_NO_BARRIER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MemberCopySentinelValueNoBarrier".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                257,
            ))
            .0,
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                257,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                257,
            ),
            UniquePtrWriteBarrierTestMemberCopySentinelValueNoBarrierTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WriteBarrierTestMemberCopySentinelValueNoBarrierTest>,
                    UniquePtrWriteBarrierTestMemberCopySentinelValueNoBarrierTest,
                >(TestFactoryImpl::<
                    WriteBarrierTestMemberCopySentinelValueNoBarrierTest,
                >::new_write_barrier_test_member_copy_sentinel_value_no_barrier_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTestMemberCopySentinelValueNoBarrierTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WRITE_BARRIER_TEST_MEMBER_COPY_SENTINEL_VALUE_NO_BARRIER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WriteBarrierTest::destroy(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestMemberCopySentinelValueNoBarrierTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestMemberCopySentinelValueNoBarrierTest),
    pub delete: unsafe fn(*mut WriteBarrierTestMemberCopySentinelValueNoBarrierTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestMemberCopySentinelValueNoBarrierTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestMemberCopySentinelValueNoBarrierTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestMemberCopySentinelValueNoBarrierTest),
    pub setup:
        unsafe fn(*mut WriteBarrierTestMemberCopySentinelValueNoBarrierTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_MEMBER_COPY_SENTINEL_VALUE_NO_BARRIER_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestMemberCopySentinelValueNoBarrierTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTestMemberCopySentinelValueNoBarrierTestVtable {
        destroy: WriteBarrierTestMemberCopySentinelValueNoBarrierTest::destroy,
        delete: |p0| unsafe {
            WriteBarrierTestMemberCopySentinelValueNoBarrierTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WriteBarrierTestMemberCopySentinelValueNoBarrierTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// =============================================================================
// Mixin support. ==============================================================
// =============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mixin {
    pub base: GarbageCollectedMixin,
    pub next: BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl Mixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: GarbageCollectedMixin::new(),
            next: <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new(),
        };
        this.base.vptr = rt::table!(MIXIN_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace::<GCed>(visitor, &raw const (*this).next);
    }

    #[inline]
    pub unsafe fn bar(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinVtable {
    pub trace: unsafe fn(*const Mixin, *mut Visitor),
    pub bar: unsafe fn(*mut Mixin),
}

pub static MIXIN_VTABLE: rt::Const<(rt::VTable<MixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MixinVtable { trace: Mixin::trace, bar: Mixin::bar },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassWithVirtual {
    pub vptr: *const rt::Table,
}

impl ClassWithVirtual {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(CLASS_WITH_VIRTUAL_VTABLE) } }

    #[inline]
    pub unsafe fn foo(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassWithVirtualVtable {
    pub foo: unsafe fn(*mut ClassWithVirtual),
}

pub static CLASS_WITH_VIRTUAL_VTABLE: rt::Const<(rt::VTable<ClassWithVirtualVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ClassWithVirtualVtable { foo: ClassWithVirtual::foo },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Child {
    pub base_class_with_virtual: ClassWithVirtual,
    pub base_mixin: Mixin,
}

impl Child {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base_class_with_virtual: ClassWithVirtual::new(), base_mixin: Mixin::new() };
        this.base_class_with_virtual.vptr = rt::table!(CHILD_VTABLE);
        this.base_mixin.base.vptr = rt::table!(CHILD_VTABLE, 1);
        this
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Mixin::trace(&raw const (*this).base_mixin, visitor);
    }

    #[inline]
    pub unsafe fn foo(this: *mut Self) {}

    #[inline]
    pub unsafe fn bar(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChildVtable {
    pub foo: unsafe fn(*mut Child),
    pub trace: unsafe fn(*const Child, *mut Visitor),
    pub bar: unsafe fn(*mut Child),
}

pub static CHILD_VTABLE: rt::Const<(rt::VTable<ChildVtable>, rt::VTable<MixinVtable>)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ChildVtable { foo: Child::foo, trace: Child::trace, bar: Child::bar },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(Child, base_mixin) as isize),
        type_info: std::ptr::null(),
        slots: MixinVtable {
            trace: |p0, p1| unsafe {
                Child::trace((p0 as *const u8).sub(offset_of!(Child, base_mixin)) as *const Child, p1)
            },
            bar: |p0| unsafe { Child::bar((p0 as *mut u8).sub(offset_of!(Child, base_mixin)) as *mut Child) },
        },
    },
));

rt::forward!(Child as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParentWithMixinPointer {
    pub vptr: *const rt::Table,
    pub mixin: BasicMember<Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl ParentWithMixinPointer {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: rt::table!(PARENT_WITH_MIXIN_POINTER_VTABLE),
            mixin: <BasicMember<Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new(),
        }
    }

    #[inline]
    pub unsafe fn set_mixin(this: *mut Self, mixin: *mut Mixin) {
        <BasicMember<Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(&raw mut (*this).mixin, mixin);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_2::<Mixin>(visitor, &raw const (*this).mixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParentWithMixinPointerVtable {
    pub trace: unsafe fn(*const ParentWithMixinPointer, *mut Visitor),
}

pub static PARENT_WITH_MIXIN_POINTER_VTABLE: rt::Const<(rt::VTable<ParentWithMixinPointerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParentWithMixinPointerVtable { trace: ParentWithMixinPointer::trace },
    },));

rt::forward!(ParentWithMixinPointer as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest {
    pub base: WriteBarrierTest,
}

impl WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let parent = make_garbage_collected::<
            ParentWithMixinPointer,
            AllocationDispatcher<ParentWithMixinPointer, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let child = make_garbage_collected::<Child, AllocationDispatcher<Child, { CanContainMixins::Yes as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        let mixin: *mut Mixin =
            if child.is_null() { std::ptr::null_mut::<Mixin>() } else { &raw mut (*child).base_mixin };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_ptr::<rt::c_void>(
                &raw mut gtest_ar,
                c"static_cast<void*>(child)".as_ptr(),
                c"static_cast<void*>(mixin)".as_ptr(),
                &(child as *mut rt::c_void),
                &(mixin as *mut rt::c_void),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                        321,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::object!(
                scope = ExpectWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::of(&[child as *mut rt::c_void])
                )
            );
            ParentWithMixinPointer::set_mixin(parent, mixin);
        }
    }
}

pub static WRITE_BARRIER_TEST_WRITE_BARRIER_ON_UNMARKED_MIXIN_APPLICATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_write_barrier_on_unmarked_mixin_application_test_test_info() {
    *WRITE_BARRIER_TEST_WRITE_BARRIER_ON_UNMARKED_MIXIN_APPLICATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WriteBarrierOnUnmarkedMixinApplication".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 316)).0, get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), 316), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), 316), UniquePtrWriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest>, UniquePtrWriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest>(TestFactoryImpl::<WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest>::new_write_barrier_test_write_barrier_on_unmarked_mixin_application_test())).0) as *mut TestFactoryBase)
    };
}

impl WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WRITE_BARRIER_TEST_WRITE_BARRIER_ON_UNMARKED_MIXIN_APPLICATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WriteBarrierTest::destroy(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest),
    pub delete: unsafe fn(*mut WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest),
    pub setup: unsafe fn(
        *mut WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_WRITE_BARRIER_ON_UNMARKED_MIXIN_APPLICATION_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTestVtable {
        destroy: WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest::destroy,
        delete: |p0| unsafe {
            WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest {
    pub base: WriteBarrierTest,
}

impl WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let parent = make_garbage_collected::<
            ParentWithMixinPointer,
            AllocationDispatcher<ParentWithMixinPointer, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let child = make_garbage_collected::<Child, AllocationDispatcher<Child, { CanContainMixins::Yes as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::try_mark_atomic(
                        HeapObjectHeader::from_object_mut(child as *mut rt::c_void)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                        332,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(child).TryMarkAtomic()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let mixin: *mut Mixin =
            if child.is_null() { std::ptr::null_mut::<Mixin>() } else { &raw mut (*child).base_mixin };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_ptr::<rt::c_void>(
                &raw mut gtest_ar,
                c"static_cast<void*>(child)".as_ptr(),
                c"static_cast<void*>(mixin)".as_ptr(),
                &(child as *mut rt::c_void),
                &(mixin as *mut rt::c_void),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                        334,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::object!(
                scope = ExpectNoWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::of(&[child as *mut rt::c_void])
                )
            );
            ParentWithMixinPointer::set_mixin(parent, mixin);
        }
    }
}

pub static WRITE_BARRIER_TEST_NO_WRITE_BARRIER_ON_MARKED_MIXIN_APPLICATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_no_write_barrier_on_marked_mixin_application_test_test_info() {
    *WRITE_BARRIER_TEST_NO_WRITE_BARRIER_ON_MARKED_MIXIN_APPLICATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NoWriteBarrierOnMarkedMixinApplication".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 328)).0, get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), 328), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), 328), UniquePtrWriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest>, UniquePtrWriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest>(TestFactoryImpl::<WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest>::new_write_barrier_test_no_write_barrier_on_marked_mixin_application_test())).0) as *mut TestFactoryBase)
    };
}

impl WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WRITE_BARRIER_TEST_NO_WRITE_BARRIER_ON_MARKED_MIXIN_APPLICATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WriteBarrierTest::destroy(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest),
    pub delete: unsafe fn(*mut WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest),
    pub setup: unsafe fn(
        *mut WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_NO_WRITE_BARRIER_ON_MARKED_MIXIN_APPLICATION_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTestVtable {
        destroy: WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest::destroy,
        delete: |p0| unsafe {
            WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest {
    pub base: NoWriteBarrierTest,
}

impl NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut object1 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        let object2 = make_garbage_collected_2::<*mut GCed, GCed, { CanContainMixins::No as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &raw mut object1,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(GCed::is_marked(object1)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                        353,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"object1->IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let mut params = WriteBarrierParams::new();
        let expected: WriteBarrierType = if HeapBase::generational_gc_supported(Heap::from_mut(TestWithHeap::get_heap(
            &raw const (*this).base.base,
        )) as *const HeapBase)
        {
            WriteBarrierType::Generational
        } else {
            WriteBarrierType::None
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<WriteBarrierType, WriteBarrierType>(&raw mut gtest_ar, c"expected".as_ptr(), c"HeapConsistency::GetWriteBarrierType( object2->next_ref().GetSlotForTesting(), object2->next_ref().Get(), params)".as_ptr(), &raw const expected, &HeapConsistency::get_write_barrier_type_void_void(<BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get_slot_for_testing(GCed::next_ref(object2)) as *const rt::c_void, <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(GCed::next_ref(object2)) as *const rt::c_void, &raw mut params));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(GCed::is_marked(object1)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                        362,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"object1->IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static NO_WRITE_BARRIER_TEST_WRITE_BARRIER_BAILOUT_WHEN_MARKING_IS_OFF_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_no_write_barrier_test_write_barrier_bailout_when_marking_is_off_test_test_info() {
    *NO_WRITE_BARRIER_TEST_WRITE_BARRIER_BAILOUT_WHEN_MARKING_IS_OFF_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"NoWriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WriteBarrierBailoutWhenMarkingIsOff".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 349)).0, get_type_id_no_write_barrier_test(), SuiteApiResolver::<NoWriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), 349), SuiteApiResolver::<NoWriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), 349), UniquePtrNoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest>, UniquePtrNoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest>(TestFactoryImpl::<NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest>::new_no_write_barrier_test_write_barrier_bailout_when_marking_is_off_test())).0) as *mut TestFactoryBase)
    };
}

impl NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NoWriteBarrierTest::construct(this as *mut NoWriteBarrierTest);
        *(this as *mut *const rt::Table) =
            rt::table!(NO_WRITE_BARRIER_TEST_WRITE_BARRIER_BAILOUT_WHEN_MARKING_IS_OFF_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NoWriteBarrierTest::destroy(this as *mut NoWriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTestVtable {
    pub destroy: unsafe fn(*mut NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest),
    pub delete: unsafe fn(*mut NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest),
    pub set_up: unsafe fn(*mut NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest),
    pub tear_down: unsafe fn(*mut NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest),
    pub test_body: unsafe fn(*mut NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest),
    pub setup:
        unsafe fn(*mut NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NO_WRITE_BARRIER_TEST_WRITE_BARRIER_BAILOUT_WHEN_MARKING_IS_OFF_TEST_VTABLE: rt::Const<(
    rt::VTable<NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTestVtable {
        destroy: NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest::destroy,
        delete: |p0| unsafe {
            NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest {
    pub base: WriteBarrierTest,
}

impl WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut object1 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        let object2 = make_garbage_collected_2::<*mut GCed, GCed, { CanContainMixins::No as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &raw mut object1,
        );
        {
            rt::object!(
                scope = ExpectWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::of(&[object1 as *mut rt::c_void])
                )
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(GCed::is_marked(object1)),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                            371,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"object1->IsMarked()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            let mut params = WriteBarrierParams::new();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<WriteBarrierType, WriteBarrierType>(&raw mut gtest_ar, c"WriteBarrierType::kMarking".as_ptr(), c"HeapConsistency::GetWriteBarrierType( object2->next_ref().GetSlotForTesting(), object2->next_ref().Get(), params)".as_ptr(), &WriteBarrierType::Marking, &HeapConsistency::get_write_barrier_type_void_void(<BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get_slot_for_testing(GCed::next_ref(object2)) as *const rt::c_void, <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(GCed::next_ref(object2)) as *const rt::c_void, &raw mut params));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            376,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            HeapConsistency::dijkstra_write_barrier(
                &raw const params,
                <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(GCed::next_ref(object2))
                    as *const rt::c_void,
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(GCed::is_marked(object1)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                            378,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"object1->IsMarked()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_TRIGGERS_WHEN_MARKING_IS_ON_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_dijkstra_write_barrier_triggers_when_marking_is_on_test_test_info() {
    *WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_TRIGGERS_WHEN_MARKING_IS_ON_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DijkstraWriteBarrierTriggersWhenMarkingIsOn".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 366)).0, get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), 366), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), 366), UniquePtrWriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest>, UniquePtrWriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest>(TestFactoryImpl::<WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest>::new_write_barrier_test_dijkstra_write_barrier_triggers_when_marking_is_on_test())).0) as *mut TestFactoryBase)
    };
}

impl WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_TRIGGERS_WHEN_MARKING_IS_ON_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WriteBarrierTest::destroy(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest),
    pub delete: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest),
    pub setup: unsafe fn(
        *mut WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_TRIGGERS_WHEN_MARKING_IS_ON_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTestVtable {
        destroy: WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest::destroy,
        delete: |p0| unsafe {
            WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest {
    pub base: WriteBarrierTest,
}

impl WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut object1 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        let object2 = make_garbage_collected_2::<*mut GCed, GCed, { CanContainMixins::No as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &raw mut object1,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::try_mark_atomic(
                        HeapObjectHeader::from_object_mut(object1 as *mut rt::c_void)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                        385,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(object1).TryMarkAtomic()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::object!(
                scope = ExpectNoWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::of(&[object1 as *mut rt::c_void])
                )
            );
            let mut params = WriteBarrierParams::new();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<WriteBarrierType, WriteBarrierType>(&raw mut gtest_ar, c"WriteBarrierType::kMarking".as_ptr(), c"HeapConsistency::GetWriteBarrierType( object2->next_ref().GetSlotForTesting(), object2->next_ref().Get(), params)".as_ptr(), &WriteBarrierType::Marking, &HeapConsistency::get_write_barrier_type_void_void(<BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get_slot_for_testing(GCed::next_ref(object2)) as *const rt::c_void, <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(GCed::next_ref(object2)) as *const rt::c_void, &raw mut params));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            392,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            HeapConsistency::dijkstra_write_barrier(
                &raw const params,
                <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(GCed::next_ref(object2))
                    as *const rt::c_void,
            );
        }
    }
}

pub static WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_BAILOUT_IF_MARKED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_dijkstra_write_barrier_bailout_if_marked_test_test_info() {
    *WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_BAILOUT_IF_MARKED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DijkstraWriteBarrierBailoutIfMarked".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 382)).0, get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), 382), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), 382), UniquePtrWriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest>, UniquePtrWriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest>(TestFactoryImpl::<WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest>::new_write_barrier_test_dijkstra_write_barrier_bailout_if_marked_test())).0) as *mut TestFactoryBase)
    };
}

impl WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_BAILOUT_IF_MARKED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WriteBarrierTest::destroy(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest),
    pub delete: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest),
    pub setup:
        unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_BAILOUT_IF_MARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTestVtable {
        destroy: WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest::destroy,
        delete: |p0| unsafe {
            WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedObject {
    pub ref_: BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl InlinedObject {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { ref_: <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new() }
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) { Visitor::trace::<GCed>(v, &raw const (*this).ref_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithInlinedArray {
    pub objects: [InlinedObject; GCedWithInlinedArray::NUM_REFERENCES],
}

impl GCedWithInlinedArray {
    pub const NUM_REFERENCES: usize = 4;

    #[inline]
    pub unsafe fn construct(this: *mut Self, value2: *mut GCed) {
        rt::construct_array(
            &raw mut (*this).objects as *mut InlinedObject,
            rt::len(&raw const (*this).objects),
            |e_1| *e_1 = InlinedObject::new(),
        );
        <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(
            &raw mut (*this).objects[2].ref_,
            value2,
        );
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) {
        for i in 0..Self::NUM_REFERENCES {
            Visitor::trace_object_inlined_object(v, (&raw const (*this).objects as *const InlinedObject).add(i));
        }
    }
}

rt::forward!(GCedWithInlinedArray as ConstructWithObject<*mut GCed>: construct(this: *mut Self, value2: *mut GCed) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest {
    pub base: WriteBarrierTest,
}

impl WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut object1 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        let object2 = make_garbage_collected_2::<*mut GCed, GCedWithInlinedArray, { CanContainMixins::No as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &raw mut object1,
        );
        {
            rt::object!(
                scope = ExpectWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::of(&[object1 as *mut rt::c_void])
                )
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(GCed::is_marked(object1)),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                            432,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"object1->IsMarked()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            let mut params = WriteBarrierParams::new();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<WriteBarrierType, WriteBarrierType>(&raw mut gtest_ar, c"WriteBarrierType::kMarking".as_ptr(), c"HeapConsistency::GetWriteBarrierType( object2->objects, params, [this]() -> HeapHandle& { return GetHeap()->GetHeapHandle(); })".as_ptr(), &WriteBarrierType::Marking, &HeapConsistency::get_write_barrier_type_void_with_callback(&raw mut (*object2).objects as *const rt::c_void, &raw mut params, move || heap::Heap::get_heap_handle(TestWithHeap::get_heap(&raw const (*this).base.base))));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            438,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            HeapConsistency::dijkstra_write_barrier_range(
                &raw const params,
                &raw mut (*object2).objects as *const rt::c_void,
                size_of::<InlinedObject>(),
                4,
                Some(TraceTraitBase::<InlinedObject>::trace_inlined_object),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(GCed::is_marked(object1)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                            442,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"object1->IsMarked()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_RANGE_TRIGGERS_WHEN_MARKING_IS_ON_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_dijkstra_write_barrier_range_triggers_when_marking_is_on_test_test_info() {
    *WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_RANGE_TRIGGERS_WHEN_MARKING_IS_ON_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 426)).0, get_type_id_write_barrier_test(), SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), 426), SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(), 426), UniquePtrWriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest>, UniquePtrWriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest>(TestFactoryImpl::<WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest>::new_write_barrier_test_dijkstra_write_barrier_range_triggers_when_marking_is_on_test())).0) as *mut TestFactoryBase)
    };
}

impl WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_RANGE_TRIGGERS_WHEN_MARKING_IS_ON_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WriteBarrierTest::destroy(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest),
    pub delete: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest),
    pub setup: unsafe fn(
        *mut WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_RANGE_TRIGGERS_WHEN_MARKING_IS_ON_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTestVtable {
        destroy: WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest::destroy,
        delete: |p0| unsafe {
            WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest {
    pub base: WriteBarrierTest,
}

impl WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut object1 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        let object2 = make_garbage_collected_2::<*mut GCed, GCedWithInlinedArray, { CanContainMixins::No as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &raw mut object1,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::try_mark_atomic(
                        HeapObjectHeader::from_object_mut(object1 as *mut rt::c_void)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                        450,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(object1).TryMarkAtomic()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::object!(
                scope = ExpectNoWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::of(&[object1 as *mut rt::c_void])
                )
            );
            let mut params = WriteBarrierParams::new();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<WriteBarrierType, WriteBarrierType>(&raw mut gtest_ar, c"WriteBarrierType::kMarking".as_ptr(), c"HeapConsistency::GetWriteBarrierType( object2->objects, params, [this]() -> HeapHandle& { return GetHeap()->GetHeapHandle(); })".as_ptr(), &WriteBarrierType::Marking, &HeapConsistency::get_write_barrier_type_void_with_callback(&raw mut (*object2).objects as *const rt::c_void, &raw mut params, move || heap::Heap::get_heap_handle(TestWithHeap::get_heap(&raw const (*this).base.base))));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            458,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            HeapConsistency::dijkstra_write_barrier_range(
                &raw const params,
                &raw mut (*object2).objects as *const rt::c_void,
                size_of::<InlinedObject>(),
                4,
                Some(TraceTraitBase::<InlinedObject>::trace_inlined_object),
            );
        }
    }
}

pub static WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_RANGE_BAILOUT_IF_MARKED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_dijkstra_write_barrier_range_bailout_if_marked_test_test_info() {
    *WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_RANGE_BAILOUT_IF_MARKED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DijkstraWriteBarrierRangeBailoutIfMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                446,
            ))
            .0,
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                446,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                446,
            ),
            UniquePtrWriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest>,
                        UniquePtrWriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest,
                    >(TestFactoryImpl::<
                        WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest,
                    >::new_write_barrier_test_dijkstra_write_barrier_range_bailout_if_marked_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_RANGE_BAILOUT_IF_MARKED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WriteBarrierTest::destroy(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest),
    pub delete: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest),
    pub setup: unsafe fn(
        *mut WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_RANGE_BAILOUT_IF_MARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTestVtable {
        destroy: WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest::destroy,
        delete: |p0| unsafe {
            WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest {
    pub base: WriteBarrierTest,
}

impl WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut object1 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        let object2 = make_garbage_collected_2::<*mut GCed, GCed, { CanContainMixins::No as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &raw mut object1,
        );
        {
            rt::object!(
                scope = ExpectWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::of(&[object1 as *mut rt::c_void])
                )
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::try_mark_atomic(
                            HeapObjectHeader::from_object_mut(object1 as *mut rt::c_void)
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc"),
                            470,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"HeapObjectHeader::FromObject(object1).TryMarkAtomic()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            let mut params = WriteBarrierParams::new();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<WriteBarrierType, WriteBarrierType>(
                    &raw mut gtest_ar,
                    c"WriteBarrierType::kMarking".as_ptr(),
                    c"HeapConsistency::GetWriteBarrierType( &object2->next_ref(), object2->next_ref().Get(), params)"
                        .as_ptr(),
                    &WriteBarrierType::Marking,
                    &HeapConsistency::get_write_barrier_type_void_void(
                        GCed::next_ref(object2) as *const rt::c_void,
                        <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(GCed::next_ref(object2))
                            as *const rt::c_void,
                        &raw mut params,
                    ),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            474,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            HeapConsistency::steele_write_barrier(
                &raw const params,
                <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(GCed::next_ref(object2))
                    as *const rt::c_void,
            );
        }
    }
}

pub static WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_WHEN_MARKING_IS_ON_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_steele_write_barrier_triggers_when_marking_is_on_test_test_info() {
    *WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_WHEN_MARKING_IS_ON_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SteeleWriteBarrierTriggersWhenMarkingIsOn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                465,
            ))
            .0,
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                465,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                465,
            ),
            UniquePtrWriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest>,
                        UniquePtrWriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest,
                    >(TestFactoryImpl::<
                        WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest,
                    >::new_write_barrier_test_steele_write_barrier_triggers_when_marking_is_on_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_WHEN_MARKING_IS_ON_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WriteBarrierTest::destroy(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest),
    pub delete: unsafe fn(*mut WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest),
    pub setup: unsafe fn(
        *mut WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_WHEN_MARKING_IS_ON_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTestVtable {
        destroy: WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest::destroy,
        delete: |p0| unsafe {
            WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest {
    pub base: WriteBarrierTest,
}

impl WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut object1 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        let object2 = make_garbage_collected_2::<*mut GCed, GCed, { CanContainMixins::No as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &raw mut object1,
        );
        {
            rt::object!(
                scope = ExpectWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::of(&[object1 as *mut rt::c_void])
                )
            );
            let mut params = WriteBarrierParams::new();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<WriteBarrierType, WriteBarrierType>(
                    &raw mut gtest_ar,
                    c"WriteBarrierType::kMarking".as_ptr(),
                    c"HeapConsistency::GetWriteBarrierType( &object2->next_ref(), object2->next_ref().Get(), params)"
                        .as_ptr(),
                    &WriteBarrierType::Marking,
                    &HeapConsistency::get_write_barrier_type_void_void(
                        GCed::next_ref(object2) as *const rt::c_void,
                        <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(GCed::next_ref(object2))
                            as *const rt::c_void,
                        &raw mut params,
                    ),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            487,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            HeapConsistency::steele_write_barrier(
                &raw const params,
                <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(GCed::next_ref(object2))
                    as *const rt::c_void,
            );
        }
    }
}

pub static WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_EVEN_IF_NOT_MARKED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_steele_write_barrier_triggers_even_if_not_marked_test_test_info() {
    *WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_EVEN_IF_NOT_MARKED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SteeleWriteBarrierTriggersEvenIfNotMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                479,
            ))
            .0,
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                479,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                479,
            ),
            UniquePtrWriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest>,
                        UniquePtrWriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest,
                    >(TestFactoryImpl::<
                        WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest,
                    >::new_write_barrier_test_steele_write_barrier_triggers_even_if_not_marked_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_EVEN_IF_NOT_MARKED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WriteBarrierTest::destroy(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTestVtable {
    pub destroy: unsafe fn(*mut WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest),
    pub delete: unsafe fn(*mut WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest),
    pub set_up: unsafe fn(*mut WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest),
    pub tear_down: unsafe fn(*mut WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest),
    pub test_body: unsafe fn(*mut WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest),
    pub setup: unsafe fn(
        *mut WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_EVEN_IF_NOT_MARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTestVtable {
        destroy: WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest::destroy,
        delete: |p0| unsafe {
            WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
