// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc

use crate::include::cppgc::allocation::{
    CanContainMixins, MakeGarbageCollectedTraitInternalAllocationDispatcher131072LargeNonFinalizable,
    MakeGarbageCollectedTraitInternalAllocationDispatcher32NormalFinalizable,
    MakeGarbageCollectedTraitInternalAllocationDispatcher32NormalNonFinalizable, make_garbage_collected,
    make_garbage_collected_allocation_handle_2, make_garbage_collected_allocation_handle_5,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::default_platform::DefaultPlatform;
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_platform::TaskPriority;
use crate::lib::algorithm::find_ptr___wrap_iter_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrConcurrentSweeperTestBackgroundSweepOfLargePageTest,
    UniquePtrConcurrentSweeperTestBackgroundSweepOfNormalPageTest,
    UniquePtrConcurrentSweeperTestDeferredFinalizationOfLargePageTest,
    UniquePtrConcurrentSweeperTestDeferredFinalizationOfNormalPageTest,
    UniquePtrConcurrentSweeperTestDestroyLargePageOnMainThreadTest,
    UniquePtrConcurrentSweeperTestIncrementalSweepingTest,
    UniquePtrConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest, allocator, make_unique,
};
use crate::lib::set::SetBasePage;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeConstIteratorBasePage, __tree_node, ne_tree_const_iterator};
use crate::lib::vector::VectorVoidPtrAllocator_2;
use crate::src::base::platform::platform::OS;
use crate::src::execution::microtask_queue::Construct;
use crate::src::heap::cppgc_internal::free_list::{FreeList, FreeListBlock};
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{
    CollectionType, CompactableSpaceHandling, FreeMemoryHandling, GCConfig, IsForcedGC, SweepingConfig,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::src::objects::string::New;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_concurrent_sweeper_test;
use crate::test_::unittests::heap::cppgc::allocation_unittest;
use crate::test_::unittests::heap::cppgc::test_platform::{DisableBackgroundTasksScope, TestPlatform};
use crate::test_::unittests::heap::cppgc::tests::{TestWithHeap, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_ptr,
    cmp_helper_ne_ptr___wrap_iter,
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

pub static G_DESTRUCTOR_CALLCOUNT: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Finalizable<const SIZE: usize> {
    pub vptr: *const rt::Table,
    pub array: [i8; SIZE],
    pub creation_thread: i32,
}

impl Finalizable<131072> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = &raw const FINALIZABLE_131072_VTABLE.0.0.slots as *const rt::Table;
        (*this).creation_thread = OS::get_current_thread_id();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const FINALIZABLE_131072_VTABLE.0.0.slots as *const rt::Table;
        *G_DESTRUCTOR_CALLCOUNT.p() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"creation_thread_".as_ptr(),
                c"v8::base::OS::GetCurrentThreadId()".as_ptr(),
                &raw const (*this).creation_thread,
                &OS::get_current_thread_id(),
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
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

impl Finalizable<32> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const FINALIZABLE_32_VTABLE.0.0.slots as *const rt::Table,
            array: rt::room!([i8; 32]),
            creation_thread: OS::get_current_thread_id(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const FINALIZABLE_32_VTABLE.0.0.slots as *const rt::Table;
        *G_DESTRUCTOR_CALLCOUNT.p() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"creation_thread_".as_ptr(),
                c"v8::base::OS::GetCurrentThreadId()".as_ptr(),
                &raw const (*this).creation_thread,
                &OS::get_current_thread_id(),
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
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Finalizable_2<const SIZE: usize> {
    pub destroy: unsafe fn(*mut Finalizable<SIZE>),
    pub delete: unsafe fn(*mut Finalizable<SIZE>),
    pub trace: unsafe fn(*const Finalizable<SIZE>, *mut Visitor),
}

pub static FINALIZABLE_131072_VTABLE: rt::Const<(rt::VTable<Finalizable_2<131072>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Finalizable_2::<131072> {
        destroy: Finalizable::<131072>::destroy,
        delete: |p0| unsafe {
            Finalizable::<131072>::destroy(p0);
            GarbageCollected::<Finalizable<131072>>::operator_delete(p0 as *mut rt::c_void);
        },
        trace: Finalizable::<131072>::trace,
    },
},));

pub static FINALIZABLE_32_VTABLE: rt::Const<(rt::VTable<Finalizable_2<32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Finalizable_2::<32> {
        destroy: Finalizable::<32>::destroy,
        delete: |p0| unsafe {
            Finalizable::<32>::destroy(p0);
            GarbageCollected::<Finalizable<32>>::operator_delete(p0 as *mut rt::c_void);
        },
        trace: Finalizable::<32>::trace,
    },
},));

impl Construct for Finalizable<131072> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { Finalizable::<131072>::construct(this) }
}

impl New for Finalizable<32> {
    #[inline(always)]
    unsafe fn new() -> Self { Finalizable::<32>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonFinalizable<const SIZE: usize> {
    pub vptr: *const rt::Table,
    pub array: [i8; SIZE],
    pub padding_to_make_size_the_same_as_finalizible: i32,
}

impl NonFinalizable<131072> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = &raw const NON_FINALIZABLE_131072_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

impl NonFinalizable<32> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const NON_FINALIZABLE_32_VTABLE.0.0.slots as *const rt::Table,
            array: [0; 32],
            padding_to_make_size_the_same_as_finalizible: 0,
        }
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

impl allocation_unittest::Construct for NonFinalizable<131072> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { NonFinalizable::<131072>::construct(this) }
}

impl New for NonFinalizable<32> {
    #[inline(always)]
    unsafe fn new() -> Self { NonFinalizable::<32>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonFinalizable_2<const SIZE: usize> {
    pub trace: unsafe fn(*const NonFinalizable<SIZE>, *mut Visitor),
}

pub static NON_FINALIZABLE_131072_VTABLE: rt::Const<(rt::VTable<NonFinalizable_2<131072>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NonFinalizable_2::<131072> { trace: NonFinalizable::<131072>::trace },
    },));

pub static NON_FINALIZABLE_32_VTABLE: rt::Const<(rt::VTable<NonFinalizable_2<32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NonFinalizable_2::<32> { trace: NonFinalizable::<32>::trace },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTest {
    pub base: TestWithHeap,
}

impl ConcurrentSweeperTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const CONCURRENT_SWEEPER_TEST_VTABLE.0.0.slots as *const rt::Table;
        *G_DESTRUCTOR_CALLCOUNT.p() = 0;
    }

    #[inline]
    pub unsafe fn start_sweeping(this: *mut Self) {
        let heap = Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap));
        TestWithHeap::reset_linear_allocation_buffers(this as *mut TestWithHeap);
        // Pretend do finish marking as StatsCollector verifies that Notify*
        // methods are called in the right order.
        StatsCollector::notify_marking_started(
            HeapBase::stats_collector(heap as *mut HeapBase),
            CollectionType::Major,
            HeapMarkingType::Atomic,
            IsForcedGC::NotForced,
        );
        StatsCollector::notify_marking_completed(HeapBase::stats_collector(heap as *mut HeapBase), 0);
        let sweeper = HeapBase::sweeper(heap as *mut HeapBase);
        let sweeping_config = SweepingConfig {
            sweeping_type: HeapSweepingType::IncrementalAndConcurrent,
            compactable_space_handling: CompactableSpaceHandling::Sweep,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
        };
        Sweeper::start(sweeper, sweeping_config);
    }

    #[inline]
    pub unsafe fn wait_for_concurrent_sweeping(this: *mut Self) {
        let heap = Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap));
        let sweeper = HeapBase::sweeper(heap as *mut HeapBase);
        Sweeper::wait_for_concurrent_sweeping_for_testing(sweeper);
    }

    #[inline]
    pub unsafe fn finish_sweeping(this: *mut Self) {
        let heap = Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap));
        let sweeper = HeapBase::sweeper(heap as *mut HeapBase);
        Sweeper::finish_if_running(sweeper);
    }

    #[inline]
    pub unsafe fn check_free_list_entries(this: *mut Self, objects: *const VectorVoidPtrAllocator_2) {
        let heap = Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)) as *const Heap;
        let backend = HeapBase::page_backend_const(heap as *const HeapBase);
        for object in rt::values(
            VectorVoidPtrAllocator_2::begin_const(objects).__i,
            VectorVoidPtrAllocator_2::end_const(objects).__i,
        ) {
            // The corresponding page could be removed.
            if PageBackend::lookup(backend, object as *const u8).is_null() {
                continue;
            }
            let header = BasePage::try_object_header_from_inner_address(BasePage::from_payload(object), object)
                as *const HeapObjectHeader;
            // try_object_header_from_inner_address returns nullptr for freelist entries.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_mutrtcvoid_const::<HeapObjectHeader>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"header".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    header,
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
                            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            116,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn page_in_backend(this: *mut Self, page: *const BasePage) -> bool {
        let heap = Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)) as *const Heap;
        let backend = HeapBase::page_backend_const(heap as *const HeapBase);
        !PageBackend::lookup(backend, page as *const u8).is_null()
    }

    #[inline]
    pub unsafe fn free_list_contains(
        this: *mut Self,
        space: *const BaseSpace,
        objects: *const VectorVoidPtrAllocator_2,
    ) -> bool {
        let heap = Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)) as *const Heap;
        let backend = HeapBase::page_backend_const(heap as *const HeapBase);
        let freelist = NormalPageSpace::free_list_const(NormalPageSpace::from_base_space(space));
        for object in rt::values(
            VectorVoidPtrAllocator_2::begin_const(objects).__i,
            VectorVoidPtrAllocator_2::end_const(objects).__i,
        ) {
            // The corresponding page could be removed.
            if PageBackend::lookup(backend, object as *const u8).is_null() {
                continue;
            }
            if !FreeList::contains_for_testing(freelist, FreeListBlock { address: object, size: 0 }) {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn mark_object(this: *mut Self, payload: *mut rt::c_void) {
        let header = HeapObjectHeader::from_object(payload);
        HeapObjectHeader::try_mark_atomic(header);
        let page = BasePage::from_payload(header as *mut rt::c_void);
        BasePage::increment_marked_bytes(
            page,
            if BasePage::is_large(page) {
                LargePage::payload_size(LargePage::from(page))
            } else {
                HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header)
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentSweeperTest),
    pub delete: unsafe fn(*mut ConcurrentSweeperTest),
    pub set_up: unsafe fn(*mut ConcurrentSweeperTest),
    pub tear_down: unsafe fn(*mut ConcurrentSweeperTest),
    pub test_body: unsafe fn(*mut ConcurrentSweeperTest),
    pub setup: unsafe fn(*mut ConcurrentSweeperTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_SWEEPER_TEST_VTABLE: rt::Const<(rt::VTable<ConcurrentSweeperTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentSweeperTestVtable {
            destroy: ConcurrentSweeperTest::destroy,
            delete: |p0| unsafe {
                ConcurrentSweeperTest::destroy(p0);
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
pub struct ConcurrentSweeperTestBackgroundSweepOfNormalPageTest {
    pub base: ConcurrentSweeperTest,
}

impl ConcurrentSweeperTestBackgroundSweepOfNormalPageTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Non finalizable objects are swept right away.
        let unmarked_object = make_garbage_collected::<
            NonFinalizable<32>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher32NormalNonFinalizable,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let marked_object = make_garbage_collected::<
            NonFinalizable<32>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher32NormalNonFinalizable,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        ConcurrentSweeperTest::mark_object(this as *mut ConcurrentSweeperTest, marked_object as *mut rt::c_void);
        let page = BasePage::from_payload(unmarked_object as *mut rt::c_void);
        let space = BasePage::space(page);
        // The test requires objects to be allocated on the same page;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasePage, *mut BasePage>(
                &raw mut gtest_ar,
                c"page".as_ptr(),
                c"BasePage::FromPayload(marked_object)".as_ptr(),
                &raw const page,
                &BasePage::from_payload(marked_object as *mut rt::c_void),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        ConcurrentSweeperTest::start_sweeping(this as *mut ConcurrentSweeperTest);
        // Wait for concurrent sweeping to finish.
        ConcurrentSweeperTest::wait_for_concurrent_sweeping(this as *mut ConcurrentSweeperTest);
        let hoh = HeapObjectHeader::from_object(marked_object as *mut rt::c_void) as *const HeapObjectHeader;
        if HeapBase::generational_gc_supported(
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *const HeapBase
        ) {
            // Check that the marked object is still marked.
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                            { AccessMode::NonAtomic as u8 },
                        >(hoh)),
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
                                __data: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            174,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"hoh.IsMarked()".as_ptr(),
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
        } else {
            // Check that the marked object was unmarked.
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                            { AccessMode::NonAtomic as u8 },
                        >(hoh)),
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
                                __data: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            177,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"hoh.IsMarked()".as_ptr(),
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
        // Check that free list entries are created right away for non-finalizable
        // objects, but not immediately returned to the space's freelist.
        {
            let mut t = rt::room!([*mut rt::c_void; 1]);
            rt::temp!(t_2, VectorVoidPtrAllocator_2);
            VectorVoidPtrAllocator_2::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<*mut rt::c_void> {
                    __begin: {
                        t = [unmarked_object as *mut rt::c_void];
                        &raw const t
                    } as *const *mut rt::c_void,
                    __size: 1,
                },
            );
            ConcurrentSweeperTest::check_free_list_entries(this as *mut ConcurrentSweeperTest, t_2.live());
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    let mut t = rt::room!([*mut rt::c_void; 1]);
                    rt::temp!(t_2, VectorVoidPtrAllocator_2);
                    VectorVoidPtrAllocator_2::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut rt::c_void> {
                            __begin: {
                                t = [unmarked_object as *mut rt::c_void];
                                &raw const t
                            } as *const *mut rt::c_void,
                            __size: 1,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ConcurrentSweeperTest::free_list_contains(
                            this as *mut ConcurrentSweeperTest,
                            space,
                            t_2.live(),
                        )),
                        expected_result: false,
                    }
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
                            __data: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        183,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FreeListContains(space, {unmarked_object})".as_ptr(),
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
        ConcurrentSweeperTest::finish_sweeping(this as *mut ConcurrentSweeperTest);
        // Check that finalizable objects are swept and put into the freelist of the
        // corresponding space.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    let mut t = rt::room!([*mut rt::c_void; 1]);
                    rt::temp!(t_2, VectorVoidPtrAllocator_2);
                    VectorVoidPtrAllocator_2::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut rt::c_void> {
                            __begin: {
                                t = [unmarked_object as *mut rt::c_void];
                                &raw const t
                            } as *const *mut rt::c_void,
                            __size: 1,
                        },
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ConcurrentSweeperTest::free_list_contains(
                            this as *mut ConcurrentSweeperTest,
                            space,
                            t_2.live(),
                        )),
                        expected_result: true,
                    }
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
                            __data: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        189,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FreeListContains(space, {unmarked_object})".as_ptr(),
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

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentSweeperTestBackgroundSweepOfNormalPageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BackgroundSweepOfNormalPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    152,
                );
                t_2.live()
            },
            get_type_id_concurrent_sweeper_test(),
            SuiteApiResolver::<ConcurrentSweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                152,
            ),
            SuiteApiResolver::<ConcurrentSweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                152,
            ),
            UniquePtrConcurrentSweeperTestBackgroundSweepOfNormalPageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentSweeperTestBackgroundSweepOfNormalPageTest>>(TestFactoryImplVtable::<ConcurrentSweeperTestBackgroundSweepOfNormalPageTest>::new_concurrent_sweeper_test_background_sweep_of_normal_page_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentSweeperTestBackgroundSweepOfNormalPageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentSweeperTest::construct(this as *mut ConcurrentSweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_SWEEPER_TEST_BACKGROUND_SWEEP_OF_NORMAL_PAGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConcurrentSweeperTest::destroy(this as *mut ConcurrentSweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTestBackgroundSweepOfNormalPageTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentSweeperTestBackgroundSweepOfNormalPageTest),
    pub delete: unsafe fn(*mut ConcurrentSweeperTestBackgroundSweepOfNormalPageTest),
    pub set_up: unsafe fn(*mut ConcurrentSweeperTestBackgroundSweepOfNormalPageTest),
    pub tear_down: unsafe fn(*mut ConcurrentSweeperTestBackgroundSweepOfNormalPageTest),
    pub test_body: unsafe fn(*mut ConcurrentSweeperTestBackgroundSweepOfNormalPageTest),
    pub setup:
        unsafe fn(*mut ConcurrentSweeperTestBackgroundSweepOfNormalPageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_SWEEPER_TEST_BACKGROUND_SWEEP_OF_NORMAL_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentSweeperTestBackgroundSweepOfNormalPageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentSweeperTestBackgroundSweepOfNormalPageTestVtable {
        destroy: ConcurrentSweeperTestBackgroundSweepOfNormalPageTest::destroy,
        delete: |p0| unsafe {
            ConcurrentSweeperTestBackgroundSweepOfNormalPageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentSweeperTestBackgroundSweepOfNormalPageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTestBackgroundSweepOfLargePageTest {
    pub base: ConcurrentSweeperTest,
}

impl ConcurrentSweeperTestBackgroundSweepOfLargePageTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Non finalizable objects are swept right away but the page is only returned
        // from the main thread.
        let unmarked_object = make_garbage_collected_allocation_handle_5::<
            NonFinalizable<131072>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher131072LargeNonFinalizable,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let marked_object = make_garbage_collected_allocation_handle_5::<
            NonFinalizable<131072>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher131072LargeNonFinalizable,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        ConcurrentSweeperTest::mark_object(this as *mut ConcurrentSweeperTest, marked_object as *mut rt::c_void);
        let unmarked_page = BasePage::from_payload(unmarked_object as *mut rt::c_void);
        let marked_page = BasePage::from_payload(marked_object as *mut rt::c_void);
        let space = BasePage::space(unmarked_page);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BaseSpace, *mut BaseSpace>(
                &raw mut gtest_ar,
                c"&space".as_ptr(),
                c"&marked_page->space()".as_ptr(),
                &{ space },
                &BasePage::space(marked_page),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        ConcurrentSweeperTest::start_sweeping(this as *mut ConcurrentSweeperTest);
        // Wait for concurrent sweeping to finish.
        ConcurrentSweeperTest::wait_for_concurrent_sweeping(this as *mut ConcurrentSweeperTest);
        let hoh = HeapObjectHeader::from_object(marked_object as *mut rt::c_void) as *const HeapObjectHeader;
        if HeapBase::generational_gc_supported(
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *const HeapBase
        ) {
            // Check that the marked object is still marked.
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                            { AccessMode::NonAtomic as u8 },
                        >(hoh)),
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
                                __data: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            215,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"hoh.IsMarked()".as_ptr(),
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
        } else {
            // Check that the marked object was unmarked.
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                            { AccessMode::NonAtomic as u8 },
                        >(hoh)),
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
                                __data: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            218,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"hoh.IsMarked()".as_ptr(),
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
        // The page should not have been removed on the background threads.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ConcurrentSweeperTest::page_in_backend(
                        this as *mut ConcurrentSweeperTest,
                        unmarked_page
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
                            __data: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        222,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PageInBackend(unmarked_page)".as_ptr(),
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
        ConcurrentSweeperTest::finish_sweeping(this as *mut ConcurrentSweeperTest);
        // Check that free list entries are created right away for non-finalizable
        // objects, but not immediately returned to the space's freelist.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ConcurrentSweeperTest::page_in_backend(
                        this as *mut ConcurrentSweeperTest,
                        unmarked_page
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
                            __data: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        228,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PageInBackend(unmarked_page)".as_ptr(),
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
        // Check that marked pages are returned to space right away.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr___wrap_iter::<*mut *mut BasePage>(
                &raw mut gtest_ar,
                c"space.end()".as_ptr(),
                c"std::find(space.begin(), space.end(), marked_page)".as_ptr(),
                &BaseSpace::end(space),
                &find_ptr___wrap_iter_2::<*mut *mut BasePage, *mut BasePage, *mut BasePage>(
                    BaseSpace::begin(space),
                    BaseSpace::end(space),
                    &raw const marked_page,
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
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CONCURRENT_SWEEPER_TEST_BACKGROUND_SWEEP_OF_LARGE_PAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_sweeper_test_background_sweep_of_large_page_test_test_info() {
    *CONCURRENT_SWEEPER_TEST_BACKGROUND_SWEEP_OF_LARGE_PAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentSweeperTestBackgroundSweepOfLargePageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BackgroundSweepOfLargePage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    192,
                );
                t_2.live()
            },
            get_type_id_concurrent_sweeper_test(),
            SuiteApiResolver::<ConcurrentSweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<ConcurrentSweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                192,
            ),
            UniquePtrConcurrentSweeperTestBackgroundSweepOfLargePageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentSweeperTestBackgroundSweepOfLargePageTest>>(TestFactoryImplVtable::<ConcurrentSweeperTestBackgroundSweepOfLargePageTest>::new_concurrent_sweeper_test_background_sweep_of_large_page_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentSweeperTestBackgroundSweepOfLargePageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentSweeperTest::construct(this as *mut ConcurrentSweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_SWEEPER_TEST_BACKGROUND_SWEEP_OF_LARGE_PAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConcurrentSweeperTest::destroy(this as *mut ConcurrentSweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTestBackgroundSweepOfLargePageTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentSweeperTestBackgroundSweepOfLargePageTest),
    pub delete: unsafe fn(*mut ConcurrentSweeperTestBackgroundSweepOfLargePageTest),
    pub set_up: unsafe fn(*mut ConcurrentSweeperTestBackgroundSweepOfLargePageTest),
    pub tear_down: unsafe fn(*mut ConcurrentSweeperTestBackgroundSweepOfLargePageTest),
    pub test_body: unsafe fn(*mut ConcurrentSweeperTestBackgroundSweepOfLargePageTest),
    pub setup:
        unsafe fn(*mut ConcurrentSweeperTestBackgroundSweepOfLargePageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_SWEEPER_TEST_BACKGROUND_SWEEP_OF_LARGE_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentSweeperTestBackgroundSweepOfLargePageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentSweeperTestBackgroundSweepOfLargePageTestVtable {
        destroy: ConcurrentSweeperTestBackgroundSweepOfLargePageTest::destroy,
        delete: |p0| unsafe {
            ConcurrentSweeperTestBackgroundSweepOfLargePageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentSweeperTestBackgroundSweepOfLargePageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTestDeferredFinalizationOfNormalPageTest {
    pub base: ConcurrentSweeperTest,
}

impl ConcurrentSweeperTestDeferredFinalizationOfNormalPageTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Finalizable types are left intact by concurrent sweeper.
        rt::object!(pages = SetBasePage::construct());
        rt::scoped!(VectorVoidPtrAllocator_2, objects = VectorVoidPtrAllocator_2::new());
        let mut space: *mut BaseSpace = std::ptr::null_mut::<BaseSpace>();
        for _ in 0..NUMBER_OF_OBJECTS {
            let object = make_garbage_collected::<
                Finalizable<32>,
                MakeGarbageCollectedTraitInternalAllocationDispatcher32NormalFinalizable,
                0,
            >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
            VectorVoidPtrAllocator_2::push_back_move_move(&raw mut objects, object as *mut rt::c_void);
            let page = BasePage::from_payload(object as *mut rt::c_void);
            SetBasePage::insert_2(pages, &raw const page);
            if space.is_null() {
                space = BasePage::space(page);
            }
        }
        ConcurrentSweeperTest::start_sweeping(this as *mut ConcurrentSweeperTest);
        // Wait for concurrent sweeping to finish.
        ConcurrentSweeperTest::wait_for_concurrent_sweeping(this as *mut ConcurrentSweeperTest);
        // Check that pages are not returned right away.
        let mut begin = SetBasePage::begin(pages);
        let end = SetBasePage::end(pages);
        while ne_tree_const_iterator::<*mut BasePage, __tree_node<*mut BasePage, *mut BasePage>>(begin, end) {
            let page = *TreeConstIteratorBasePage::deref::<*mut BasePage>(&raw const begin);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<__wrap_iter<*mut *mut BasePage>, __wrap_iter<*mut *mut BasePage>>(
                    &raw mut gtest_ar,
                    c"space->end()".as_ptr(),
                    c"std::find(space->begin(), space->end(), page)".as_ptr(),
                    &BaseSpace::end(space),
                    &find_ptr___wrap_iter_2::<*mut *mut BasePage, *mut BasePage, *mut BasePage>(
                        BaseSpace::begin(space),
                        BaseSpace::end(space),
                        &raw const page,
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
                            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            258,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            TreeConstIteratorBasePage::inc(&raw mut begin);
        }
        // Check that finalizable objects are left intact in pages.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ConcurrentSweeperTest::free_list_contains(
                        this as *mut ConcurrentSweeperTest,
                        space,
                        &raw const objects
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
                            __data: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        261,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FreeListContains(*space, objects)".as_ptr(),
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
        // No finalizers have been executed.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        ConcurrentSweeperTest::finish_sweeping(this as *mut ConcurrentSweeperTest);
        // Check that finalizable objects are swept and turned into freelist entries.
        ConcurrentSweeperTest::check_free_list_entries(this as *mut ConcurrentSweeperTest, &raw const objects);
        // Check that space's freelist contains these entries.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ConcurrentSweeperTest::free_list_contains(
                        this as *mut ConcurrentSweeperTest,
                        space,
                        &raw const objects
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
                            __data: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        270,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FreeListContains(*space, objects)".as_ptr(),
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
        // Check that finalizers have been executed.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kNumberOfObjects".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                NUMBER_OF_OBJECTS_STATIC.p(),
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        272,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CONCURRENT_SWEEPER_TEST_DEFERRED_FINALIZATION_OF_NORMAL_PAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_sweeper_test_deferred_finalization_of_normal_page_test_test_info() {
    *CONCURRENT_SWEEPER_TEST_DEFERRED_FINALIZATION_OF_NORMAL_PAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentSweeperTestDeferredFinalizationOfNormalPageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeferredFinalizationOfNormalPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_concurrent_sweeper_test(),
            SuiteApiResolver::<ConcurrentSweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver::<ConcurrentSweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrConcurrentSweeperTestDeferredFinalizationOfNormalPageTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<ConcurrentSweeperTestDeferredFinalizationOfNormalPageTest>,
                >(TestFactoryImplVtable::<
                    ConcurrentSweeperTestDeferredFinalizationOfNormalPageTest,
                >::new_concurrent_sweeper_test_deferred_finalization_of_normal_page_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const NUMBER_OF_OBJECTS: usize = 10;

pub static NUMBER_OF_OBJECTS_STATIC: rt::Const<usize> = rt::Const::new(NUMBER_OF_OBJECTS);

impl ConcurrentSweeperTestDeferredFinalizationOfNormalPageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentSweeperTest::construct(this as *mut ConcurrentSweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_SWEEPER_TEST_DEFERRED_FINALIZATION_OF_NORMAL_PAGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConcurrentSweeperTest::destroy(this as *mut ConcurrentSweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTestDeferredFinalizationOfNormalPageTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentSweeperTestDeferredFinalizationOfNormalPageTest),
    pub delete: unsafe fn(*mut ConcurrentSweeperTestDeferredFinalizationOfNormalPageTest),
    pub set_up: unsafe fn(*mut ConcurrentSweeperTestDeferredFinalizationOfNormalPageTest),
    pub tear_down: unsafe fn(*mut ConcurrentSweeperTestDeferredFinalizationOfNormalPageTest),
    pub test_body: unsafe fn(*mut ConcurrentSweeperTestDeferredFinalizationOfNormalPageTest),
    pub setup:
        unsafe fn(*mut ConcurrentSweeperTestDeferredFinalizationOfNormalPageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_SWEEPER_TEST_DEFERRED_FINALIZATION_OF_NORMAL_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentSweeperTestDeferredFinalizationOfNormalPageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentSweeperTestDeferredFinalizationOfNormalPageTestVtable {
        destroy: ConcurrentSweeperTestDeferredFinalizationOfNormalPageTest::destroy,
        delete: |p0| unsafe {
            ConcurrentSweeperTestDeferredFinalizationOfNormalPageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentSweeperTestDeferredFinalizationOfNormalPageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTestDeferredFinalizationOfLargePageTest {
    pub base: ConcurrentSweeperTest,
}

impl ConcurrentSweeperTestDeferredFinalizationOfLargePageTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = make_garbage_collected_allocation_handle_2::<Finalizable<131072>, { CanContainMixins::No as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        let page = BasePage::from_payload(object as *mut rt::c_void);
        let space = BasePage::space(page);
        ConcurrentSweeperTest::start_sweeping(this as *mut ConcurrentSweeperTest);
        // Wait for concurrent sweeping to finish.
        ConcurrentSweeperTest::wait_for_concurrent_sweeping(this as *mut ConcurrentSweeperTest);
        // Check that the page is not returned to the space.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<__wrap_iter<*mut *mut BasePage>, __wrap_iter<*mut *mut BasePage>>(
                &raw mut gtest_ar,
                c"space.end()".as_ptr(),
                c"std::find(space.begin(), space.end(), page)".as_ptr(),
                &BaseSpace::end(space),
                &find_ptr___wrap_iter_2::<*mut *mut BasePage, *mut BasePage, *mut BasePage>(
                    BaseSpace::begin(space),
                    BaseSpace::end(space),
                    &raw const page,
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
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        289,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Check that no destructors have been executed yet.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        291,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        ConcurrentSweeperTest::finish_sweeping(this as *mut ConcurrentSweeperTest);
        // Check that the destructor was executed.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &1,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        296,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Check that page was unmapped.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ConcurrentSweeperTest::page_in_backend(
                        this as *mut ConcurrentSweeperTest,
                        page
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
                            __data: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        298,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PageInBackend(page)".as_ptr(),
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

pub static CONCURRENT_SWEEPER_TEST_DEFERRED_FINALIZATION_OF_LARGE_PAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_sweeper_test_deferred_finalization_of_large_page_test_test_info() {
    *CONCURRENT_SWEEPER_TEST_DEFERRED_FINALIZATION_OF_LARGE_PAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentSweeperTestDeferredFinalizationOfLargePageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeferredFinalizationOfLargePage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    275,
                );
                t_2.live()
            },
            get_type_id_concurrent_sweeper_test(),
            SuiteApiResolver::<ConcurrentSweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                275,
            ),
            SuiteApiResolver::<ConcurrentSweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                275,
            ),
            UniquePtrConcurrentSweeperTestDeferredFinalizationOfLargePageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentSweeperTestDeferredFinalizationOfLargePageTest>>(TestFactoryImplVtable::<ConcurrentSweeperTestDeferredFinalizationOfLargePageTest>::new_concurrent_sweeper_test_deferred_finalization_of_large_page_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentSweeperTestDeferredFinalizationOfLargePageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentSweeperTest::construct(this as *mut ConcurrentSweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_SWEEPER_TEST_DEFERRED_FINALIZATION_OF_LARGE_PAGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConcurrentSweeperTest::destroy(this as *mut ConcurrentSweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTestDeferredFinalizationOfLargePageTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentSweeperTestDeferredFinalizationOfLargePageTest),
    pub delete: unsafe fn(*mut ConcurrentSweeperTestDeferredFinalizationOfLargePageTest),
    pub set_up: unsafe fn(*mut ConcurrentSweeperTestDeferredFinalizationOfLargePageTest),
    pub tear_down: unsafe fn(*mut ConcurrentSweeperTestDeferredFinalizationOfLargePageTest),
    pub test_body: unsafe fn(*mut ConcurrentSweeperTestDeferredFinalizationOfLargePageTest),
    pub setup:
        unsafe fn(*mut ConcurrentSweeperTestDeferredFinalizationOfLargePageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_SWEEPER_TEST_DEFERRED_FINALIZATION_OF_LARGE_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentSweeperTestDeferredFinalizationOfLargePageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentSweeperTestDeferredFinalizationOfLargePageTestVtable {
        destroy: ConcurrentSweeperTestDeferredFinalizationOfLargePageTest::destroy,
        delete: |p0| unsafe {
            ConcurrentSweeperTestDeferredFinalizationOfLargePageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentSweeperTestDeferredFinalizationOfLargePageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTestDestroyLargePageOnMainThreadTest {
    pub base: ConcurrentSweeperTest,
}

impl ConcurrentSweeperTestDestroyLargePageOnMainThreadTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This test fails with TSAN when large pages are destroyed concurrently
        // without proper support by the backend.
        let object = make_garbage_collected_allocation_handle_5::<
            NonFinalizable<131072>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher131072LargeNonFinalizable,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let page = BasePage::from_payload(object as *mut rt::c_void);
        ConcurrentSweeperTest::start_sweeping(this as *mut ConcurrentSweeperTest);
        // Allocating another large object should not race here.
        make_garbage_collected_allocation_handle_5::<
            NonFinalizable<131072>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher131072LargeNonFinalizable,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        // Wait for concurrent sweeping to finish.
        ConcurrentSweeperTest::wait_for_concurrent_sweeping(this as *mut ConcurrentSweeperTest);
        ConcurrentSweeperTest::finish_sweeping(this as *mut ConcurrentSweeperTest);
        // Check that page was unmapped.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ConcurrentSweeperTest::page_in_backend(
                        this as *mut ConcurrentSweeperTest,
                        page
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
                            __data: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        320,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PageInBackend(page)".as_ptr(),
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

pub static CONCURRENT_SWEEPER_TEST_DESTROY_LARGE_PAGE_ON_MAIN_THREAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_sweeper_test_destroy_large_page_on_main_thread_test_test_info() {
    *CONCURRENT_SWEEPER_TEST_DESTROY_LARGE_PAGE_ON_MAIN_THREAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentSweeperTestDestroyLargePageOnMainThreadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DestroyLargePageOnMainThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    301,
                );
                t_2.live()
            },
            get_type_id_concurrent_sweeper_test(),
            SuiteApiResolver::<ConcurrentSweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                301,
            ),
            SuiteApiResolver::<ConcurrentSweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                301,
            ),
            UniquePtrConcurrentSweeperTestDestroyLargePageOnMainThreadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentSweeperTestDestroyLargePageOnMainThreadTest>>(TestFactoryImplVtable::<ConcurrentSweeperTestDestroyLargePageOnMainThreadTest>::new_concurrent_sweeper_test_destroy_large_page_on_main_thread_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentSweeperTestDestroyLargePageOnMainThreadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentSweeperTest::construct(this as *mut ConcurrentSweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_SWEEPER_TEST_DESTROY_LARGE_PAGE_ON_MAIN_THREAD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConcurrentSweeperTest::destroy(this as *mut ConcurrentSweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTestDestroyLargePageOnMainThreadTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentSweeperTestDestroyLargePageOnMainThreadTest),
    pub delete: unsafe fn(*mut ConcurrentSweeperTestDestroyLargePageOnMainThreadTest),
    pub set_up: unsafe fn(*mut ConcurrentSweeperTestDestroyLargePageOnMainThreadTest),
    pub tear_down: unsafe fn(*mut ConcurrentSweeperTestDestroyLargePageOnMainThreadTest),
    pub test_body: unsafe fn(*mut ConcurrentSweeperTestDestroyLargePageOnMainThreadTest),
    pub setup:
        unsafe fn(*mut ConcurrentSweeperTestDestroyLargePageOnMainThreadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_SWEEPER_TEST_DESTROY_LARGE_PAGE_ON_MAIN_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentSweeperTestDestroyLargePageOnMainThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentSweeperTestDestroyLargePageOnMainThreadTestVtable {
        destroy: ConcurrentSweeperTestDestroyLargePageOnMainThreadTest::destroy,
        delete: |p0| unsafe {
            ConcurrentSweeperTestDestroyLargePageOnMainThreadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentSweeperTestDestroyLargePageOnMainThreadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTestIncrementalSweepingTest {
    pub base: ConcurrentSweeperTest,
}

impl ConcurrentSweeperTestIncrementalSweepingTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            disable_concurrent_sweeper = DisableBackgroundTasksScope::construct(TestWithPlatform::get_platform(
                &raw const (*this).base.base.base
            ))
        );
        let object = TestWithPlatform::get_platform(&raw const (*this).base.base.base) as *mut DefaultPlatform;
        let _task_runner = rt::scoped(DefaultPlatform::get_foreground_task_runner(object, TaskPriority::UserBlocking));
        // Create two unmarked objects.
        make_garbage_collected::<
            Finalizable<32>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher32NormalFinalizable,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        make_garbage_collected_allocation_handle_2::<Finalizable<131072>, { CanContainMixins::No as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        // Create two marked objects.
        let marked_normal_object = make_garbage_collected::<
            Finalizable<32>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher32NormalFinalizable,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let marked_large_object = make_garbage_collected_allocation_handle_2::<
            Finalizable<131072>,
            { CanContainMixins::No as i32 },
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let marked_normal_header = HeapObjectHeader::from_object(marked_normal_object as *mut rt::c_void);
        let marked_large_header = HeapObjectHeader::from_object(marked_large_object as *mut rt::c_void);
        ConcurrentSweeperTest::mark_object(this as *mut ConcurrentSweeperTest, marked_normal_object as *mut rt::c_void);
        ConcurrentSweeperTest::mark_object(this as *mut ConcurrentSweeperTest, marked_large_object as *mut rt::c_void);
        ConcurrentSweeperTest::start_sweeping(this as *mut ConcurrentSweeperTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        349,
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
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(marked_normal_header)),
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
                            __data: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        350,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marked_normal_header.IsMarked()".as_ptr(),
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
        // Live large objects are eagerly swept.
        if HeapBase::generational_gc_supported(
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *const HeapBase
        ) {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                            { AccessMode::NonAtomic as u8 },
                        >(marked_large_header)),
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
                                __data: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            353,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"marked_large_header.IsMarked()".as_ptr(),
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
        } else {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                            { AccessMode::NonAtomic as u8 },
                        >(marked_large_header)),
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
                                __data: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            355,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"marked_large_header.IsMarked()".as_ptr(),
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
        // Wait for incremental sweeper to finish.
        TestPlatform::run_all_foreground_tasks(TestWithPlatform::get_platform(&raw const (*this).base.base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &2,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        if HeapBase::generational_gc_supported(
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *const HeapBase
        ) {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                            { AccessMode::NonAtomic as u8 },
                        >(marked_normal_header)),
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
                                __data: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            364,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"marked_normal_header.IsMarked()".as_ptr(),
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
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                            { AccessMode::NonAtomic as u8 },
                        >(marked_large_header)),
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
                                __data: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            365,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"marked_large_header.IsMarked()".as_ptr(),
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
        } else {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                            { AccessMode::NonAtomic as u8 },
                        >(marked_normal_header)),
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
                                __data: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            367,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"marked_normal_header.IsMarked()".as_ptr(),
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
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                            { AccessMode::NonAtomic as u8 },
                        >(marked_large_header)),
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
                                __data: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            368,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"marked_large_header.IsMarked()".as_ptr(),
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
        ConcurrentSweeperTest::finish_sweeping(this as *mut ConcurrentSweeperTest);
    }
}

pub static CONCURRENT_SWEEPER_TEST_INCREMENTAL_SWEEPING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_concurrent_sweeper_test_incremental_sweeping_test_test_info() {
    *CONCURRENT_SWEEPER_TEST_INCREMENTAL_SWEEPING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentSweeperTestIncrementalSweepingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IncrementalSweeping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    323,
                );
                t_2.live()
            },
            get_type_id_concurrent_sweeper_test(),
            SuiteApiResolver::<ConcurrentSweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                323,
            ),
            SuiteApiResolver::<ConcurrentSweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                323,
            ),
            UniquePtrConcurrentSweeperTestIncrementalSweepingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentSweeperTestIncrementalSweepingTest>>(TestFactoryImplVtable::<ConcurrentSweeperTestIncrementalSweepingTest>::new_concurrent_sweeper_test_incremental_sweeping_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentSweeperTestIncrementalSweepingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentSweeperTest::construct(this as *mut ConcurrentSweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_SWEEPER_TEST_INCREMENTAL_SWEEPING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConcurrentSweeperTest::destroy(this as *mut ConcurrentSweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTestIncrementalSweepingTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentSweeperTestIncrementalSweepingTest),
    pub delete: unsafe fn(*mut ConcurrentSweeperTestIncrementalSweepingTest),
    pub set_up: unsafe fn(*mut ConcurrentSweeperTestIncrementalSweepingTest),
    pub tear_down: unsafe fn(*mut ConcurrentSweeperTestIncrementalSweepingTest),
    pub test_body: unsafe fn(*mut ConcurrentSweeperTestIncrementalSweepingTest),
    pub setup: unsafe fn(*mut ConcurrentSweeperTestIncrementalSweepingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_SWEEPER_TEST_INCREMENTAL_SWEEPING_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentSweeperTestIncrementalSweepingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentSweeperTestIncrementalSweepingTestVtable {
        destroy: ConcurrentSweeperTestIncrementalSweepingTest::destroy,
        delete: |p0| unsafe {
            ConcurrentSweeperTestIncrementalSweepingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentSweeperTestIncrementalSweepingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest {
    pub base: ConcurrentSweeperTest,
}

impl ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest {
    pub unsafe fn test_body(this: *mut Self) {
        TestWithHeap::precise_gc(&raw mut (*this).base.base);
        // First, allocate the full page of finalizable objects.
        let objects_to_allocated: usize = 2302;
        let first_obj = make_garbage_collected::<
            Finalizable<32>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher32NormalFinalizable,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let finalizable_page = BasePage::from_inner_address(
            HeapBase::from(TestWithHeap::get_heap_handle(&raw const (*this).base.base)),
            first_obj as *mut rt::c_void,
        );
        for _ in 1..objects_to_allocated {
            make_garbage_collected::<
                Finalizable<32>,
                MakeGarbageCollectedTraitInternalAllocationDispatcher32NormalFinalizable,
                0,
            >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        }
        // Then, allocate a new unfinalizable object on a fresh page. We do that so
        // that the sweeper on allocation doesn't allocate a new page.
        let non_finalizable = make_garbage_collected::<
            NonFinalizable<32>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher32NormalNonFinalizable,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let non_finalizable_page = BasePage::from_inner_address(
            HeapBase::from(TestWithHeap::get_heap_handle(&raw const (*this).base.base)),
            non_finalizable as *mut rt::c_void,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr::<BasePage>(
                &raw mut gtest_ar,
                c"finalizable_page".as_ptr(),
                c"non_finalizable_page".as_ptr(),
                &raw const finalizable_page,
                &raw const non_finalizable_page,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        395,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // Start the GC without sweeping.
        Heap::collect_garbage(Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)), TEST_BODY_CONFIG);
        ConcurrentSweeperTest::wait_for_concurrent_sweeping(this as *mut ConcurrentSweeperTest);
        // Allocate and sweep.
        let allocated_after_sweeping = make_garbage_collected::<
            Finalizable<32>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher32NormalFinalizable,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        // Check that the empty page of finalizable objects was returned.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasePage, *mut BasePage>(
                &raw mut gtest_ar,
                c"finalizable_page".as_ptr(),
                c"NormalPage::FromInnerAddress(&HeapBase::From(GetHeapHandle()), allocated_after_sweeping)".as_ptr(),
                &raw const finalizable_page,
                &BasePage::from_inner_address(
                    HeapBase::from(TestWithHeap::get_heap_handle(&raw const (*this).base.base)),
                    allocated_after_sweeping as *mut rt::c_void,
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
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        412,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CONCURRENT_SWEEPER_TEST_SWEEP_ON_ALLOCATION_RETURN_EMPTY_PAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_sweeper_test_sweep_on_allocation_return_empty_page_test_test_info() {
    *CONCURRENT_SWEEPER_TEST_SWEEP_ON_ALLOCATION_RETURN_EMPTY_PAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SweepOnAllocationReturnEmptyPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    374,
                );
                t_2.live()
            },
            get_type_id_concurrent_sweeper_test(),
            SuiteApiResolver::<ConcurrentSweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                374,
            ),
            SuiteApiResolver::<ConcurrentSweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                374,
            ),
            UniquePtrConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest>,
                >(TestFactoryImplVtable::<
                    ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest,
                >::new_concurrent_sweeper_test_sweep_on_allocation_return_empty_page_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Start the GC without sweeping.
pub const TEST_BODY_CONFIG: GCConfig = GCConfig {
    collection_type: CollectionType::Major,
    stack_state: EmbedderStackState::NoHeapPointers,
    marking_type: HeapMarkingType::Atomic,
    sweeping_type: HeapSweepingType::IncrementalAndConcurrent,
    free_memory_handling: FreeMemoryHandling::RetainMemory,
    is_forced_gc: IsForcedGC::NotForced,
};

impl ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentSweeperTest::construct(this as *mut ConcurrentSweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_SWEEPER_TEST_SWEEP_ON_ALLOCATION_RETURN_EMPTY_PAGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConcurrentSweeperTest::destroy(this as *mut ConcurrentSweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest),
    pub delete: unsafe fn(*mut ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest),
    pub set_up: unsafe fn(*mut ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest),
    pub tear_down: unsafe fn(*mut ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest),
    pub test_body: unsafe fn(*mut ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest),
    pub setup:
        unsafe fn(*mut ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_SWEEPER_TEST_SWEEP_ON_ALLOCATION_RETURN_EMPTY_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTestVtable {
        destroy: ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest::destroy,
        delete: |p0| unsafe {
            ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
