// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/write-barrier-unittest.cc

use crate::include::cppgc::heap;
use crate::include::cppgc::allocation::{
    CanContainMixins, MakeGarbageCollectedTraitInternalAllocationDispatcher, make_garbage_collected,
    make_garbage_collected_4,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::heap::HeapMarkingType;
use crate::include::cppgc::heap_consistency::HeapConsistency;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::internal::write_barrier::{WriteBarrier, WriteBarrierParams, WriteBarrierType};
use crate::include::cppgc::member::{
    BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7, BasicMemberMixinStrongMemberTag_3,
};
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::sentinel_pointer::SENTINEL_POINTER;
use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitBase};
use crate::include::cppgc::visitor::Visitor;
use crate::lib::algorithm::{find_ptr___wrap_iter_2, find_void};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    UniquePtrMarker, UniquePtrMarkerBase, UniquePtrNoWriteBarrierTestBailoutWhenMarkingIsOffTest,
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
    make_unique_8, shared_ptr,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{
    VectorHeapObjectHeaderPtrAllocator_2, VectorHeapObjectHeaderPtrPairAllocator, VectorVoidPtrAllocator_2,
};
use crate::src::d8::d8_console::Construct;
use crate::src::heap::base::worklist::WorklistLocal;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, IsForcedGC, MarkingConfig};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marker::{Marker, MarkerBase};
use crate::src::heap::cppgc_internal::marking_state::{BasicMarkingState, MarkingStateBase, MutatorMarkingState};
use crate::src::objects::string::New;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_void_void;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_no_write_barrier_test, get_type_id_write_barrier_test,
};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::Call;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::test_::unittests::heap::cppgc::tests::{TestWithHeap, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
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
    pub objects: VectorVoidPtrAllocator_2,
    pub headers: VectorHeapObjectHeaderPtrAllocator_2,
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
        VectorVoidPtrAllocator_2::construct_from_initializer_list(&raw mut (*this).objects, objects);
        (*this).headers = VectorHeapObjectHeaderPtrAllocator_2::new();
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        58,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        59,
                        <basic_string<i8>>::to_string_view({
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
            VectorHeapObjectHeaderPtrAllocator_2::push_back_move_move(
                &raw mut (*this).headers,
                HeapObjectHeader::from_object(object),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                            { AccessMode::NonAtomic as u8 },
                        >(
                            *VectorHeapObjectHeaderPtrAllocator_2::back(&raw mut (*this).headers)
                        )),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size: 57,
                                _of: std::marker::PhantomData,
                            },
                            62,
                            <basic_string<i8>>::to_string_view({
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
                let pos = find_ptr___wrap_iter_2::<*mut *mut rt::c_void, *const rt::c_void, *mut rt::c_void>(
                    VectorVoidPtrAllocator_2::begin(&raw mut (*this).objects),
                    VectorVoidPtrAllocator_2::end(&raw mut (*this).objects),
                    &raw const item.base_object_payload,
                );
                if !eq_wrap_iter::<*mut rt::c_void>(pos, VectorVoidPtrAllocator_2::end(&raw mut (*this).objects)) {
                    VectorVoidPtrAllocator_2::erase_ptr___wrap_iter(
                        &raw mut (*this).objects,
                        __wrap_iter::<*const *mut rt::c_void>::from_ptr(pos),
                    );
                }
            }
        }
        let mut item = std::ptr::null_mut::<HeapObjectHeader>();
        while WorklistLocal::<*mut HeapObjectHeader, 64>::pop((*this).write_barrier_worklist, &raw mut item) {
            let pos = find_void::<u8>(
                VectorVoidPtrAllocator_2::begin(&raw mut (*this).objects),
                VectorVoidPtrAllocator_2::end(&raw mut (*this).objects),
                &HeapObjectHeader::object_start(item),
            );
            if !eq_wrap_iter::<*mut rt::c_void>(pos, VectorVoidPtrAllocator_2::end(&raw mut (*this).objects)) {
                VectorVoidPtrAllocator_2::erase_ptr___wrap_iter(
                    &raw mut (*this).objects,
                    __wrap_iter::<*const *mut rt::c_void>::from_ptr(pos),
                );
            }
        }
        let mut item = std::ptr::null_mut::<HeapObjectHeader>();
        while WorklistLocal::<*mut HeapObjectHeader, 16>::pop((*this).retrace_marked_objects_worklist, &raw mut item) {
            let pos = find_void::<u8>(
                VectorVoidPtrAllocator_2::begin(&raw mut (*this).objects),
                VectorVoidPtrAllocator_2::end(&raw mut (*this).objects),
                &HeapObjectHeader::object_start(item),
            );
            if !eq_wrap_iter::<*mut rt::c_void>(pos, VectorVoidPtrAllocator_2::end(&raw mut (*this).objects)) {
                VectorVoidPtrAllocator_2::erase_ptr___wrap_iter(
                    &raw mut (*this).objects,
                    __wrap_iter::<*const *mut rt::c_void>::from_ptr(pos),
                );
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(VectorVoidPtrAllocator_2::empty(
                        &raw const (*this).objects
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        91,
                        <basic_string<i8>>::to_string_view({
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
            VectorHeapObjectHeaderPtrAllocator_2::begin(&raw mut (*this).headers).__i,
            VectorHeapObjectHeaderPtrAllocator_2::end(&raw mut (*this).headers).__i,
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size: 57,
                                _of: std::marker::PhantomData,
                            },
                            93,
                            <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        96,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        97,
                        <basic_string<i8>>::to_string_view({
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
        VectorHeapObjectHeaderPtrAllocator_2::destroy(&raw mut (*this).headers);
        VectorVoidPtrAllocator_2::destroy(&raw mut (*this).objects);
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
    pub headers: VectorHeapObjectHeaderPtrPairAllocator,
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
        (*this).headers = VectorHeapObjectHeaderPtrPairAllocator::new();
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        119,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        120,
                        <basic_string<i8>>::to_string_view({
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
            let header = HeapObjectHeader::from_object(object);
            let a = HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(header);
            VectorHeapObjectHeaderPtrPairAllocator::emplace_back::<
                *mut HeapObjectHeader,
                bool,
                *mut *mut HeapObjectHeader,
                bool,
            >(&raw mut (*this).headers, header, a);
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        128,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        129,
                        <basic_string<i8>>::to_string_view({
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
            VectorHeapObjectHeaderPtrPairAllocator::begin(&raw mut (*this).headers).__i,
            VectorHeapObjectHeaderPtrPairAllocator::end(&raw mut (*this).headers).__i,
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
        VectorHeapObjectHeaderPtrPairAllocator::destroy(&raw mut (*this).headers);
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
    pub next: BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            next: BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::from_mutrtcvoid(std::ptr::null_mut::<
                rt::c_void,
            >()),
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, next: *mut Self) {
        BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::construct(&raw mut (*this).next, next);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) { Visitor::trace::<Self>(v, &raw const (*this).next); }

    #[inline]
    pub unsafe fn is_marked(this: *const Self) -> bool {
        HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(HeapObjectHeader::from_object_2(
            this as *const rt::c_void,
        ))
    }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, next: *mut Self) {
        BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::assign_ptr(&raw mut (*this).next, next);
    }

    #[inline]
    pub unsafe fn next_ref(this: *mut Self) -> *mut BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7 {
        &raw mut (*this).next
    }
}

impl New for GCed {
    #[inline(always)]
    unsafe fn new() -> Self { GCed::new() }
}

impl Construct<*mut GCed> for GCed {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, next: *mut Self) { GCed::construct(this, next) }
}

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
        *(this as *mut *const rt::Table) = &raw const WRITE_BARRIER_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).internal_heap = Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap));
        {
            rt::temp!(t, shared_ptr<TestPlatform>);
            rt::temp!(t_2, UniquePtrMarker);
            let p = (*this).internal_heap;
            *t.p() = TestWithPlatform::get_platform_handle(&raw const (*this).base.base);
            *t_2.p() = make_unique_8::<HeapBase, *mut Platform, MarkingConfig, Marker>(
                p as *mut HeapBase,
                &raw mut (*(*t.live()).get()).base.base,
                IncrementalMarkingScope::INCREMENTAL_CONFIG,
            );
            let a = t_2.live();
            UniquePtrMarkerBase::assign::<Marker, default_delete<Marker>>(
                TestWithHeap::get_marker_ref(this as *mut TestWithHeap),
                a,
            );
        }
        (*this).marker = (*TestWithHeap::get_marker_ref(this as *mut TestWithHeap)).get();
        MarkerBase::start_marking((*this).marker);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WRITE_BARRIER_TEST_VTABLE.0.0.slots as *const rt::Table;
        MarkerBase::clear_all_worklists_for_testing((*this).marker);
        UniquePtrMarkerBase::reset_marker_base(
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
        *(this as *mut *const rt::Table) = &raw const NO_WRITE_BARRIER_TEST_VTABLE.0.0.slots as *const rt::Table;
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size: 57,
                                _of: std::marker::PhantomData,
                            },
                            194,
                            <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWriteBarrierTestEnableDisableIncrementalMarkingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EnableDisableIncrementalMarking".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    191,
                );
                t_2.live()
            },
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                191,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                191,
            ),
            UniquePtrWriteBarrierTestEnableDisableIncrementalMarkingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WriteBarrierTestEnableDisableIncrementalMarkingTest>>(TestFactoryImplVtable::<WriteBarrierTestEnableDisableIncrementalMarkingTest>::new_write_barrier_test_enable_disable_incremental_marking_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTestEnableDisableIncrementalMarkingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WRITE_BARRIER_TEST_ENABLE_DISABLE_INCREMENTAL_MARKING_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        let object1 = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let object2 = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        {
            rt::object!(
                scope = ExpectWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::<*mut rt::c_void> {
                        __begin: &[object1 as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                        __size: 1
                    }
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size: 57,
                                _of: std::marker::PhantomData,
                            },
                            203,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size: 57,
                                _of: std::marker::PhantomData,
                            },
                            205,
                            <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWriteBarrierTestTriggersWhenMarkingIsOnTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TriggersWhenMarkingIsOn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    198,
                );
                t_2.live()
            },
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                198,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                198,
            ),
            UniquePtrWriteBarrierTestTriggersWhenMarkingIsOnTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WriteBarrierTestTriggersWhenMarkingIsOnTest>>(TestFactoryImplVtable::<WriteBarrierTestTriggersWhenMarkingIsOnTest>::new_write_barrier_test_triggers_when_marking_is_on_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTestTriggersWhenMarkingIsOnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WRITE_BARRIER_TEST_TRIGGERS_WHEN_MARKING_IS_ON_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        let object1 = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let object2 = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        212,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        214,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNoWriteBarrierTestBailoutWhenMarkingIsOffTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NoWriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BailoutWhenMarkingIsOff".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    209,
                );
                t_2.live()
            },
            get_type_id_no_write_barrier_test(),
            SuiteApiResolver::<NoWriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                209,
            ),
            SuiteApiResolver::<NoWriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                209,
            ),
            UniquePtrNoWriteBarrierTestBailoutWhenMarkingIsOffTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NoWriteBarrierTestBailoutWhenMarkingIsOffTest>>(TestFactoryImplVtable::<NoWriteBarrierTestBailoutWhenMarkingIsOffTest>::new_no_write_barrier_test_bailout_when_marking_is_off_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NoWriteBarrierTestBailoutWhenMarkingIsOffTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NoWriteBarrierTest::construct(this as *mut NoWriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const NO_WRITE_BARRIER_TEST_BAILOUT_WHEN_MARKING_IS_OFF_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        let object1 = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let object2 = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::try_mark_atomic(
                        HeapObjectHeader::from_object(object1 as *mut rt::c_void)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        220,
                        <basic_string<i8>>::to_string_view({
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
                    initializer_list::<*mut rt::c_void> {
                        __begin: &[object1 as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                        __size: 1
                    }
                )
            );
            GCed::set_next(object2, object1);
        }
    }
}

pub static WRITE_BARRIER_TEST_BAILOUT_IF_MARKED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_bailout_if_marked_test_test_info() {
    *WRITE_BARRIER_TEST_BAILOUT_IF_MARKED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWriteBarrierTestBailoutIfMarkedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BailoutIfMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    217,
                );
                t_2.live()
            },
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                217,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                217,
            ),
            UniquePtrWriteBarrierTestBailoutIfMarkedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WriteBarrierTestBailoutIfMarkedTest>>(TestFactoryImplVtable::<WriteBarrierTestBailoutIfMarkedTest>::new_write_barrier_test_bailout_if_marked_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTestBailoutIfMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WRITE_BARRIER_TEST_BAILOUT_IF_MARKED_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        let mut object1 = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        {
            rt::object!(
                scope = ExpectNoWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::<*mut rt::c_void> {
                        __begin: &[object1 as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                        __size: 1
                    }
                )
            );
            let object2 = make_garbage_collected_4::<*mut GCed, GCed, { CanContainMixins::No as i32 }>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                &raw mut object1,
            );
            let object2_header = HeapObjectHeader::from_object(object2 as *mut rt::c_void);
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size: 57,
                                _of: std::marker::PhantomData,
                            },
                            233,
                            <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWriteBarrierTestMemberInitializingStoreNoBarrierTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MemberInitializingStoreNoBarrier".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    227,
                );
                t_2.live()
            },
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                227,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                227,
            ),
            UniquePtrWriteBarrierTestMemberInitializingStoreNoBarrierTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WriteBarrierTestMemberInitializingStoreNoBarrierTest>>(TestFactoryImplVtable::<WriteBarrierTestMemberInitializingStoreNoBarrierTest>::new_write_barrier_test_member_initializing_store_no_barrier_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTestMemberInitializingStoreNoBarrierTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WRITE_BARRIER_TEST_MEMBER_INITIALIZING_STORE_NO_BARRIER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
        let obj = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let ref_obj = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let m2 = GCed::next_ref(ref_obj);
        rt::local!(m3 = BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::construct(obj));
        {
            rt::object!(
                scope = ExpectWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::<*mut rt::c_void> {
                        __begin: &[obj as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                        __size: 1
                    }
                )
            );
            BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::assign(m2, m3);
        }
    }
}

pub static WRITE_BARRIER_TEST_MEMBER_REFERENCE_ASSIGN_MEMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_member_reference_assign_member_test_test_info() {
    *WRITE_BARRIER_TEST_MEMBER_REFERENCE_ASSIGN_MEMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWriteBarrierTestMemberReferenceAssignMemberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MemberReferenceAssignMember".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    237,
                );
                t_2.live()
            },
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                237,
            ),
            UniquePtrWriteBarrierTestMemberReferenceAssignMemberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WriteBarrierTestMemberReferenceAssignMemberTest>>(TestFactoryImplVtable::<WriteBarrierTestMemberReferenceAssignMemberTest>::new_write_barrier_test_member_reference_assign_member_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTestMemberReferenceAssignMemberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WRITE_BARRIER_TEST_MEMBER_REFERENCE_ASSIGN_MEMBER_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        let obj = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let m = GCed::next_ref(obj);
        {
            rt::object!(
                scope = ExpectNoWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::<*mut rt::c_void>::new()
                )
            );
            BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::assign_sentinel_pointer(m, SENTINEL_POINTER);
        }
    }
}

pub static WRITE_BARRIER_TEST_MEMBER_SET_SENTINEL_VALUE_NO_BARRIER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_member_set_sentinel_value_no_barrier_test_test_info() {
    *WRITE_BARRIER_TEST_MEMBER_SET_SENTINEL_VALUE_NO_BARRIER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWriteBarrierTestMemberSetSentinelValueNoBarrierTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MemberSetSentinelValueNoBarrier".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    248,
                );
                t_2.live()
            },
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                248,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                248,
            ),
            UniquePtrWriteBarrierTestMemberSetSentinelValueNoBarrierTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WriteBarrierTestMemberSetSentinelValueNoBarrierTest>>(TestFactoryImplVtable::<WriteBarrierTestMemberSetSentinelValueNoBarrierTest>::new_write_barrier_test_member_set_sentinel_value_no_barrier_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTestMemberSetSentinelValueNoBarrierTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WRITE_BARRIER_TEST_MEMBER_SET_SENTINEL_VALUE_NO_BARRIER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
        let obj1 = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let m1 = GCed::next_ref(obj1);
        BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::assign_sentinel_pointer(m1, SENTINEL_POINTER);
        {
            rt::object!(
                scope = ExpectNoWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::<*mut rt::c_void>::new()
                )
            );
            let obj2 = make_garbage_collected::<
                GCed,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                0,
            >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
            BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::assign(GCed::next_ref(obj2), m1);
        }
    }
}

pub static WRITE_BARRIER_TEST_MEMBER_COPY_SENTINEL_VALUE_NO_BARRIER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_member_copy_sentinel_value_no_barrier_test_test_info() {
    *WRITE_BARRIER_TEST_MEMBER_COPY_SENTINEL_VALUE_NO_BARRIER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWriteBarrierTestMemberCopySentinelValueNoBarrierTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MemberCopySentinelValueNoBarrier".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    257,
                );
                t_2.live()
            },
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                257,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                257,
            ),
            UniquePtrWriteBarrierTestMemberCopySentinelValueNoBarrierTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WriteBarrierTestMemberCopySentinelValueNoBarrierTest>>(TestFactoryImplVtable::<WriteBarrierTestMemberCopySentinelValueNoBarrierTest>::new_write_barrier_test_member_copy_sentinel_value_no_barrier_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTestMemberCopySentinelValueNoBarrierTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WRITE_BARRIER_TEST_MEMBER_COPY_SENTINEL_VALUE_NO_BARRIER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
    pub next: BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7,
}

impl Mixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: GarbageCollectedMixin::new(),
            next: BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::new(),
        };
        this.base.vptr = &raw const MIXIN_VTABLE.0.0.slots as *const rt::Table;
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
    pub unsafe fn new() -> Self { Self { vptr: &raw const CLASS_WITH_VIRTUAL_VTABLE.0.0.slots as *const rt::Table } }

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
        this.base_class_with_virtual.vptr = &raw const CHILD_VTABLE.0.0.slots as *const rt::Table;
        this.base_mixin.base.vptr = &raw const CHILD_VTABLE.0.1.slots as *const rt::Table;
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

impl New for Child {
    #[inline(always)]
    unsafe fn new() -> Self { Child::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParentWithMixinPointer {
    pub vptr: *const rt::Table,
    pub mixin: BasicMemberMixinStrongMemberTag_3,
}

impl ParentWithMixinPointer {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const PARENT_WITH_MIXIN_POINTER_VTABLE.0.0.slots as *const rt::Table,
            mixin: BasicMemberMixinStrongMemberTag_3::new(),
        }
    }

    #[inline]
    pub unsafe fn set_mixin(this: *mut Self, mixin: *mut Mixin) {
        BasicMemberMixinStrongMemberTag_3::assign_ptr(&raw mut (*this).mixin, mixin);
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

impl New for ParentWithMixinPointer {
    #[inline(always)]
    unsafe fn new() -> Self { ParentWithMixinPointer::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest {
    pub base: WriteBarrierTest,
}

impl WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let parent = make_garbage_collected::<
            ParentWithMixinPointer,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                ParentWithMixinPointer,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let child = make_garbage_collected::<
            Child,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<Child, { CanContainMixins::Yes as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let mixin: *mut Mixin =
            if child.is_null() { std::ptr::null_mut::<Mixin>() } else { &raw mut (*child).base_mixin };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_void_void(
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
                    initializer_list::<*mut rt::c_void> {
                        __begin: &[child as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                        __size: 1
                    }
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WriteBarrierOnUnmarkedMixinApplication".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    316,
                );
                t_2.live()
            },
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                316,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                316,
            ),
            UniquePtrWriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest>,
                >(TestFactoryImplVtable::<
                    WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest,
                >::new_write_barrier_test_write_barrier_on_unmarked_mixin_application_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTestWriteBarrierOnUnmarkedMixinApplicationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WRITE_BARRIER_TEST_WRITE_BARRIER_ON_UNMARKED_MIXIN_APPLICATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                ParentWithMixinPointer,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let child = make_garbage_collected::<
            Child,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<Child, { CanContainMixins::Yes as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::try_mark_atomic(
                        HeapObjectHeader::from_object(child as *mut rt::c_void)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        332,
                        <basic_string<i8>>::to_string_view({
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
            cmp_helper_ne_void_void(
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
                    initializer_list::<*mut rt::c_void> {
                        __begin: &[child as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                        __size: 1
                    }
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NoWriteBarrierOnMarkedMixinApplication".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    328,
                );
                t_2.live()
            },
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                328,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                328,
            ),
            UniquePtrWriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest>,
                >(TestFactoryImplVtable::<
                    WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest,
                >::new_write_barrier_test_no_write_barrier_on_marked_mixin_application_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTestNoWriteBarrierOnMarkedMixinApplicationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WRITE_BARRIER_TEST_NO_WRITE_BARRIER_ON_MARKED_MIXIN_APPLICATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
        let mut object1 = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let object2 = make_garbage_collected_4::<*mut GCed, GCed, { CanContainMixins::No as i32 }>(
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        353,
                        <basic_string<i8>>::to_string_view({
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
        let expected: WriteBarrierType = if HeapBase::generational_gc_supported(Heap::from(TestWithHeap::get_heap(
            &raw const (*this).base.base,
        )) as *const HeapBase)
        {
            WriteBarrierType::Generational
        } else {
            WriteBarrierType::None
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<WriteBarrierType, WriteBarrierType>(&raw mut gtest_ar, c"expected".as_ptr(), c"HeapConsistency::GetWriteBarrierType( object2->next_ref().GetSlotForTesting(), object2->next_ref().Get(), params)".as_ptr(), &raw const expected, &HeapConsistency::get_write_barrier_type_void_void(BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::get_slot_for_testing(GCed::next_ref(object2)) as *const rt::c_void, BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::get(GCed::next_ref(object2)) as *const rt::c_void, &raw mut params));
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        362,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NoWriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WriteBarrierBailoutWhenMarkingIsOff".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    349,
                );
                t_2.live()
            },
            get_type_id_no_write_barrier_test(),
            SuiteApiResolver::<NoWriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                349,
            ),
            SuiteApiResolver::<NoWriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                349,
            ),
            UniquePtrNoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest>,
                >(TestFactoryImplVtable::<
                    NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest,
                >::new_no_write_barrier_test_write_barrier_bailout_when_marking_is_off_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NoWriteBarrierTestWriteBarrierBailoutWhenMarkingIsOffTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NoWriteBarrierTest::construct(this as *mut NoWriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const NO_WRITE_BARRIER_TEST_WRITE_BARRIER_BAILOUT_WHEN_MARKING_IS_OFF_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
        let mut object1 = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let object2 = make_garbage_collected_4::<*mut GCed, GCed, { CanContainMixins::No as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &raw mut object1,
        );
        {
            rt::object!(
                scope = ExpectWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::<*mut rt::c_void> {
                        __begin: &[object1 as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                        __size: 1
                    }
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size: 57,
                                _of: std::marker::PhantomData,
                            },
                            371,
                            <basic_string<i8>>::to_string_view({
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
                EqHelper::compare::<WriteBarrierType, WriteBarrierType>(&raw mut gtest_ar, c"WriteBarrierType::kMarking".as_ptr(), c"HeapConsistency::GetWriteBarrierType( object2->next_ref().GetSlotForTesting(), object2->next_ref().Get(), params)".as_ptr(), &WriteBarrierType::Marking, &HeapConsistency::get_write_barrier_type_void_void(BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::get_slot_for_testing(GCed::next_ref(object2)) as *const rt::c_void, BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::get(GCed::next_ref(object2)) as *const rt::c_void, &raw mut params));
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
                BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::get(GCed::next_ref(object2))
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size: 57,
                                _of: std::marker::PhantomData,
                            },
                            378,
                            <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DijkstraWriteBarrierTriggersWhenMarkingIsOn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    366,
                );
                t_2.live()
            },
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                366,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                366,
            ),
            UniquePtrWriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest>>(TestFactoryImplVtable::<WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest>::new_write_barrier_test_dijkstra_write_barrier_triggers_when_marking_is_on_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTestDijkstraWriteBarrierTriggersWhenMarkingIsOnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_TRIGGERS_WHEN_MARKING_IS_ON_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
        let mut object1 = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let object2 = make_garbage_collected_4::<*mut GCed, GCed, { CanContainMixins::No as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &raw mut object1,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::try_mark_atomic(
                        HeapObjectHeader::from_object(object1 as *mut rt::c_void)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        385,
                        <basic_string<i8>>::to_string_view({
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
                    initializer_list::<*mut rt::c_void> {
                        __begin: &[object1 as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                        __size: 1
                    }
                )
            );
            let mut params = WriteBarrierParams::new();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<WriteBarrierType, WriteBarrierType>(&raw mut gtest_ar, c"WriteBarrierType::kMarking".as_ptr(), c"HeapConsistency::GetWriteBarrierType( object2->next_ref().GetSlotForTesting(), object2->next_ref().Get(), params)".as_ptr(), &WriteBarrierType::Marking, &HeapConsistency::get_write_barrier_type_void_void(BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::get_slot_for_testing(GCed::next_ref(object2)) as *const rt::c_void, BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::get(GCed::next_ref(object2)) as *const rt::c_void, &raw mut params));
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
                BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::get(GCed::next_ref(object2))
                    as *const rt::c_void,
            );
        }
    }
}

pub static WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_BAILOUT_IF_MARKED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_dijkstra_write_barrier_bailout_if_marked_test_test_info() {
    *WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_BAILOUT_IF_MARKED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DijkstraWriteBarrierBailoutIfMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    382,
                );
                t_2.live()
            },
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                382,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                382,
            ),
            UniquePtrWriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest>>(TestFactoryImplVtable::<WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest>::new_write_barrier_test_dijkstra_write_barrier_bailout_if_marked_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTestDijkstraWriteBarrierBailoutIfMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_BAILOUT_IF_MARKED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
    pub ref_: BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7,
}

impl InlinedObject {
    #[inline]
    pub unsafe fn new() -> Self { Self { ref_: BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::new() } }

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
        BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::construct(&raw mut (*this).objects[2].ref_, value2);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) {
        for i in 0..Self::NUM_REFERENCES {
            Visitor::trace_object_inlined_object(v, (&raw const (*this).objects as *const InlinedObject).add(i));
        }
    }
}

impl Construct<*mut GCed> for GCedWithInlinedArray {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value2: *mut GCed) { GCedWithInlinedArray::construct(this, value2) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest {
    pub base: WriteBarrierTest,
}

impl WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut object1 = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let object2 = make_garbage_collected_4::<*mut GCed, GCedWithInlinedArray, { CanContainMixins::No as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &raw mut object1,
        );
        {
            rt::object!(
                scope = ExpectWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::<*mut rt::c_void> {
                        __begin: &[object1 as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                        __size: 1
                    }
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size: 57,
                                _of: std::marker::PhantomData,
                            },
                            432,
                            <basic_string<i8>>::to_string_view({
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
                EqHelper::compare::<WriteBarrierType, WriteBarrierType>(&raw mut gtest_ar, c"WriteBarrierType::kMarking".as_ptr(), c"HeapConsistency::GetWriteBarrierType( object2->objects, params, [this]() -> HeapHandle& { return GetHeap()->GetHeapHandle(); })".as_ptr(), &WriteBarrierType::Marking, &HeapConsistency::get_write_barrier_type_void_with_callback::<WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTestTestBodyClosure>(&raw mut (*object2).objects as *const rt::c_void, &raw mut params, WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTestTestBodyClosure { this_: this }));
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size: 57,
                                _of: std::marker::PhantomData,
                            },
                            442,
                            <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    426,
                );
                t_2.live()
            },
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                426,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                426,
            ),
            UniquePtrWriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest>>(TestFactoryImplVtable::<WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest>::new_write_barrier_test_dijkstra_write_barrier_range_triggers_when_marking_is_on_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTestTestBodyClosure {
    pub this_: *mut WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest,
}

impl WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut HeapHandle {
        heap::Heap::get_heap_handle(TestWithHeap::get_heap(&raw const (*(*this).this_).base.base))
    }
}

impl WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_RANGE_TRIGGERS_WHEN_MARKING_IS_ON_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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

impl Call for WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> *mut HeapHandle {
        WriteBarrierTestDijkstraWriteBarrierRangeTriggersWhenMarkingIsOnTestTestBodyClosure::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest {
    pub base: WriteBarrierTest,
}

impl WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut object1 = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let object2 = make_garbage_collected_4::<*mut GCed, GCedWithInlinedArray, { CanContainMixins::No as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &raw mut object1,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::try_mark_atomic(
                        HeapObjectHeader::from_object(object1 as *mut rt::c_void)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        450,
                        <basic_string<i8>>::to_string_view({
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
                    initializer_list::<*mut rt::c_void> {
                        __begin: &[object1 as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                        __size: 1
                    }
                )
            );
            let mut params = WriteBarrierParams::new();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<WriteBarrierType, WriteBarrierType>(&raw mut gtest_ar, c"WriteBarrierType::kMarking".as_ptr(), c"HeapConsistency::GetWriteBarrierType( object2->objects, params, [this]() -> HeapHandle& { return GetHeap()->GetHeapHandle(); })".as_ptr(), &WriteBarrierType::Marking, &HeapConsistency::get_write_barrier_type_void_with_callback::<WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTestTestBodyClosure>(&raw mut (*object2).objects as *const rt::c_void, &raw mut params, WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTestTestBodyClosure { this_: this }));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DijkstraWriteBarrierRangeBailoutIfMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    446,
                );
                t_2.live()
            },
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                446,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                446,
            ),
            UniquePtrWriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest>>(TestFactoryImplVtable::<WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest>::new_write_barrier_test_dijkstra_write_barrier_range_bailout_if_marked_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTestTestBodyClosure {
    pub this_: *mut WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest,
}

impl WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut HeapHandle {
        heap::Heap::get_heap_handle(TestWithHeap::get_heap(&raw const (*(*this).this_).base.base))
    }
}

impl WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WRITE_BARRIER_TEST_DIJKSTRA_WRITE_BARRIER_RANGE_BAILOUT_IF_MARKED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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

impl Call for WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> *mut HeapHandle {
        WriteBarrierTestDijkstraWriteBarrierRangeBailoutIfMarkedTestTestBodyClosure::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest {
    pub base: WriteBarrierTest,
}

impl WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut object1 = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let object2 = make_garbage_collected_4::<*mut GCed, GCed, { CanContainMixins::No as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &raw mut object1,
        );
        {
            rt::object!(
                scope = ExpectWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::<*mut rt::c_void> {
                        __begin: &[object1 as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                        __size: 1
                    }
                )
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::try_mark_atomic(
                            HeapObjectHeader::from_object(object1 as *mut rt::c_void)
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size: 57,
                                _of: std::marker::PhantomData,
                            },
                            470,
                            <basic_string<i8>>::to_string_view({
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
                        BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::get(GCed::next_ref(object2))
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
                BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::get(GCed::next_ref(object2))
                    as *const rt::c_void,
            );
        }
    }
}

pub static WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_WHEN_MARKING_IS_ON_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_steele_write_barrier_triggers_when_marking_is_on_test_test_info() {
    *WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_WHEN_MARKING_IS_ON_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SteeleWriteBarrierTriggersWhenMarkingIsOn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    465,
                );
                t_2.live()
            },
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                465,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                465,
            ),
            UniquePtrWriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest>>(TestFactoryImplVtable::<WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest>::new_write_barrier_test_steele_write_barrier_triggers_when_marking_is_on_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTestSteeleWriteBarrierTriggersWhenMarkingIsOnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_WHEN_MARKING_IS_ON_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
        let mut object1 = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let object2 = make_garbage_collected_4::<*mut GCed, GCed, { CanContainMixins::No as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &raw mut object1,
        );
        {
            rt::object!(
                scope = ExpectWriteBarrierFires::construct(
                    WriteBarrierTest::marker(this as *const WriteBarrierTest),
                    initializer_list::<*mut rt::c_void> {
                        __begin: &[object1 as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                        __size: 1
                    }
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
                        BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::get(GCed::next_ref(object2))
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
                BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_7::get(GCed::next_ref(object2))
                    as *const rt::c_void,
            );
        }
    }
}

pub static WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_EVEN_IF_NOT_MARKED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_write_barrier_test_steele_write_barrier_triggers_even_if_not_marked_test_test_info() {
    *WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_EVEN_IF_NOT_MARKED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SteeleWriteBarrierTriggersEvenIfNotMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    479,
                );
                t_2.live()
            },
            get_type_id_write_barrier_test(),
            SuiteApiResolver::<WriteBarrierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                479,
            ),
            SuiteApiResolver::<WriteBarrierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                479,
            ),
            UniquePtrWriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest>>(TestFactoryImplVtable::<WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest>::new_write_barrier_test_steele_write_barrier_triggers_even_if_not_marked_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTestSteeleWriteBarrierTriggersEvenIfNotMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WriteBarrierTest::construct(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WRITE_BARRIER_TEST_STEELE_WRITE_BARRIER_TRIGGERS_EVEN_IF_NOT_MARKED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
