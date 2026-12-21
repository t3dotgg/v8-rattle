// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::{New, make_garbage_collected};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use crate::include::cppgc::trace_trait::Trace;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_platform::TaskPriority;
use crate::lib::algorithm::find_wrap_iter;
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
use crate::lib::string::string;
use crate::lib::tree::ne_tree_const_iterator;
use crate::lib::vector::vector;
use crate::src::base::platform::platform::OS;
use crate::src::heap::cppgc_internal::free_list::FreeListBlock;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{
    CollectionType, CompactableSpaceHandling, FreeMemoryHandling, GCConfig, IsForcedGC, SweepingConfig,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, NormalPageSpace};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_concurrent_sweeper_test;
use crate::test_::unittests::heap::cppgc::test_platform::DisableBackgroundTasksScope;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_ne_5, cmp_helper_ne_wrap_iter,
    expect_eq, expect_eq_2, expect_false, expect_false_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub static G_DESTRUCTOR_CALLCOUNT: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Finalizable<const SIZE: usize> {
    pub vptr: Ptr<rt::Table>,
    pub array: [i8; SIZE],
    pub creation_thread: i32,
}

pub type LargeFinalizable = Finalizable<131072>;

pub type NormalFinalizable = Finalizable<32>;

impl LargeFinalizable {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().vptr = Ptr::new(rt::table!(FINALIZABLE_131072_VTABLE));
        self.m().creation_thread = OS::get_current_thread_id();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FINALIZABLE_131072_VTABLE));
        *G_DESTRUCTOR_CALLCOUNT.p().m() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
        expect_eq_2!(
            self.creation_thread.p(),
            Ptr::to(&mut OS::get_current_thread_id()),
            i32,
            i32,
            c"creation_thread_",
            c"v8::base::OS::GetCurrentThreadId()",
            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
            39
        );
    }
}

impl NormalFinalizable {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(FINALIZABLE_32_VTABLE)),
            array: rt::room!([i8; 32]),
            creation_thread: OS::get_current_thread_id(),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FINALIZABLE_32_VTABLE));
        *G_DESTRUCTOR_CALLCOUNT.p().m() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
        expect_eq_2!(
            self.creation_thread.p(),
            Ptr::to(&mut OS::get_current_thread_id()),
            i32,
            i32,
            c"creation_thread_",
            c"v8::base::OS::GetCurrentThreadId()",
            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
            39
        );
    }
}

impl<const SIZE: usize> Finalizable<SIZE> {
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<FinalizableVtable<SIZE>>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn trace(&self, p1: Ptr<Visitor>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizableVtable<const SIZE: usize> {
    pub destroy: unsafe fn(*mut Finalizable<SIZE>),
    pub delete: unsafe fn(*mut Finalizable<SIZE>),
    pub trace: unsafe fn(*const Finalizable<SIZE>, *mut Visitor),
}

pub type LargeFinalizableVtable = FinalizableVtable<131072>;

pub static FINALIZABLE_131072_VTABLE: rt::Const<(rt::VTable<LargeFinalizableVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LargeFinalizableVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<LargeFinalizable>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
    },
},));

rt::derives!([const SIZE: usize] Finalizable<SIZE> as GarbageCollected<Finalizable<SIZE>>);

pub type NormalFinalizableVtable = FinalizableVtable<32>;

pub static FINALIZABLE_32_VTABLE: rt::Const<(rt::VTable<NormalFinalizableVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: NormalFinalizableVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<NormalFinalizable>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
    },
},));

rt::forward!(NormalFinalizable as New: new() -> Self = Self::new);

impl<const SIZE: usize> Trace for Finalizable<SIZE> {
    #[inline(always)]
    unsafe fn trace(&self, p1: Ptr<Visitor>) { Finalizable::<SIZE>::trace(self, p1) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonFinalizable<const SIZE: usize> {
    pub vptr: Ptr<rt::Table>,
    pub array: [i8; SIZE],
    pub padding_to_make_size_the_same_as_finalizible: i32,
}

pub type LargeNonFinalizable = NonFinalizable<131072>;

impl LargeNonFinalizable {
    #[inline]
    pub unsafe fn construct(&self) { self.m().vptr = Ptr::new(rt::table!(NON_FINALIZABLE_131072_VTABLE)); }
}

pub type NormalNonFinalizable = NonFinalizable<32>;

impl NormalNonFinalizable {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(NON_FINALIZABLE_32_VTABLE)),
            array: [0; 32],
            padding_to_make_size_the_same_as_finalizible: 0,
        }
    }
}

rt::forward!(NormalNonFinalizable as New: new() -> Self = Self::new);

impl<const SIZE: usize> NonFinalizable<SIZE> {
    #[inline]
    pub unsafe fn trace(&self, p1: Ptr<Visitor>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonFinalizableVtable<const SIZE: usize> {
    pub trace: unsafe fn(*const NonFinalizable<SIZE>, *mut Visitor),
}

pub type LargeNonFinalizableVtable = NonFinalizableVtable<131072>;

pub static NON_FINALIZABLE_131072_VTABLE: rt::Const<(rt::VTable<LargeNonFinalizableVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LargeNonFinalizableVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
    },));

rt::derives!([const SIZE: usize] NonFinalizable<SIZE> as GarbageCollected<NonFinalizable<SIZE>>);

pub type NormalNonFinalizableVtable = NonFinalizableVtable<32>;

pub static NON_FINALIZABLE_32_VTABLE: rt::Const<(rt::VTable<NormalNonFinalizableVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: NormalNonFinalizableVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
    },));

impl<const SIZE: usize> Trace for NonFinalizable<SIZE> {
    #[inline(always)]
    unsafe fn trace(&self, p1: Ptr<Visitor>) { NonFinalizable::<SIZE>::trace(self, p1) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTest {
    pub base: TestWithHeap,
}

rt::derives!(ConcurrentSweeperTest, base: TestWithHeap);

impl ConcurrentSweeperTest {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONCURRENT_SWEEPER_TEST_VTABLE));
        *G_DESTRUCTOR_CALLCOUNT.p().m() = 0;
    }

    #[inline]
    pub unsafe fn start_sweeping(&self) {
        let heap = Heap::from_mut(self.get_heap());
        self.reset_linear_allocation_buffers();
        // Pretend do finish marking as StatsCollector verifies that Notify*
        // methods are called in the right order.
        heap.stats_collector().notify_marking_started(
            CollectionType::Major,
            HeapMarkingType::Atomic,
            IsForcedGC::NotForced,
        );
        heap.stats_collector().notify_marking_completed(0);
        let sweeper = heap.sweeper_mut();
        let sweeping_config = SweepingConfig {
            sweeping_type: HeapSweepingType::IncrementalAndConcurrent,
            compactable_space_handling: CompactableSpaceHandling::Sweep,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
        };
        sweeper.start(sweeping_config);
    }

    #[inline]
    pub unsafe fn wait_for_concurrent_sweeping(&self) {
        let heap = Heap::from_mut(self.get_heap());
        let sweeper = heap.sweeper_mut();
        sweeper.wait_for_concurrent_sweeping_for_testing();
    }

    #[inline]
    pub unsafe fn finish_sweeping(&self) {
        let heap = Heap::from_mut(self.get_heap());
        let sweeper = heap.sweeper_mut();
        sweeper.finish_if_running();
    }

    #[inline]
    pub unsafe fn check_free_list_entries(&self, objects: Ptr<vector<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>>) {
        let heap = Heap::from_mut(self.get_heap());
        let backend = heap.page_backend();
        for object in rt::values(objects.begin().__i, objects.end().__i) {
            // The corresponding page could be removed.
            if backend.lookup(object.cast()).is_null() {
                continue;
            }
            let header = BasePage::from_payload_mut(object).try_object_header_from_inner_address_mut(object);
            // try_object_header_from_inner_address returns nullptr for freelist entries.
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<HeapObjectHeader>(c"nullptr".p(), c"header".p(), Ptr::null(), header));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(),
                        116,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }

    #[inline]
    pub unsafe fn page_in_backend(&self, page: Ptr<BasePage>) -> bool {
        let heap = Heap::from_mut(self.get_heap());
        let backend = heap.page_backend();
        !backend.lookup(page.cast()).is_null()
    }

    #[inline]
    pub unsafe fn free_list_contains(
        &self,
        space: Ptr<BaseSpace>,
        objects: Ptr<vector<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>>,
    ) -> bool {
        let heap = Heap::from_mut(self.get_heap());
        let backend = heap.page_backend();
        let freelist = NormalPageSpace::from(space).free_list();
        for object in rt::values(objects.begin().__i, objects.end().__i) {
            // The corresponding page could be removed.
            if backend.lookup(object.cast()).is_null() {
                continue;
            }
            if !freelist.contains_for_testing(FreeListBlock { address: object, size: 0 }) {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn mark_object(&self, payload: Ptr<rt::c_void>) {
        let header = HeapObjectHeader::from_object_mut(payload);
        header.try_mark_atomic();
        let page = BasePage::from_payload_mut(header.cast());
        page.increment_marked_bytes(if page.is_large() {
            LargePage::from_mut(page).payload_size()
        } else {
            header.allocated_size::<{ AccessMode::NonAtomic as u8 }>()
        });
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
        type_info: ptr::null(),
        slots: ConcurrentSweeperTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTestBackgroundSweepOfNormalPageTest {
    pub base: ConcurrentSweeperTest,
}

rt::derives!(ConcurrentSweeperTestBackgroundSweepOfNormalPageTest, base: ConcurrentSweeperTest);

impl ConcurrentSweeperTestBackgroundSweepOfNormalPageTest {
    pub unsafe fn test_body(&self) {
        // Non finalizable objects are swept right away.
        let unmarked_object = make_garbage_collected::<NormalNonFinalizable>(self.get_allocation_handle());
        let marked_object = make_garbage_collected::<NormalNonFinalizable>(self.get_allocation_handle());
        self.mark_object(marked_object.cast());
        let page = BasePage::from_payload_mut(unmarked_object.cast());
        let space = page.space();
        // The test requires objects to be allocated on the same page;
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasePage>, Ptr<BasePage>, ()>(c"page".p(), c"BasePage::FromPayload(marked_object)".p(), page.p(), Ptr::to(&mut BasePage::from_payload_mut(marked_object.cast()))));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(),
                            164,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        self.start_sweeping();
        // Wait for concurrent sweeping to finish.
        self.wait_for_concurrent_sweeping();
        let hoh = HeapObjectHeader::from_object_mut(marked_object.cast());
        if Heap::from_mut(self.get_heap()).generational_gc_supported() {
            // Check that the marked object is still marked.
            expect_true_2!(
                hoh.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
                c"hoh.IsMarked()",
                174
            );
        } else {
            // Check that the marked object was unmarked.
            expect_false_2!(
                hoh.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
                c"hoh.IsMarked()",
                177
            );
        }
        // Check that free list entries are created right away for non-finalizable
        // objects, but not immediately returned to the space's freelist.
        self.check_free_list_entries(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[unmarked_object.cast()]))).0,
        ));
        expect_false!(
            self.free_list_contains(
                space,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[unmarked_object.cast()]))).0
                )
            ),
            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
            c"FreeListContains(space, {unmarked_object})",
            183
        );
        self.finish_sweeping();
        // Check that finalizable objects are swept and put into the freelist of the
        // corresponding space.
        expect_true_2!(
            self.free_list_contains(
                space,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[unmarked_object.cast()]))).0
                )
            ),
            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
            c"FreeListContains(space, {unmarked_object})",
            189
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentSweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"BackgroundSweepOfNormalPage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 152)).0), get_type_id_concurrent_sweeper_test(), SuiteApiResolver::<ConcurrentSweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(), 152), SuiteApiResolver::<ConcurrentSweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(), 152), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentSweeperTestBackgroundSweepOfNormalPageTest>(TestFactoryImpl::<ConcurrentSweeperTestBackgroundSweepOfNormalPageTest>::new_concurrent_sweeper_test_background_sweep_of_normal_page_test())).0).release().cast())
    };
}

impl ConcurrentSweeperTestBackgroundSweepOfNormalPageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentSweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_SWEEPER_TEST_BACKGROUND_SWEEP_OF_NORMAL_PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentSweeperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentSweeperTestBackgroundSweepOfNormalPageTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTestBackgroundSweepOfLargePageTest {
    pub base: ConcurrentSweeperTest,
}

rt::derives!(ConcurrentSweeperTestBackgroundSweepOfLargePageTest, base: ConcurrentSweeperTest);

impl ConcurrentSweeperTestBackgroundSweepOfLargePageTest {
    pub unsafe fn test_body(&self) {
        // Non finalizable objects are swept right away but the page is only returned
        // from the main thread.
        let unmarked_object = make_garbage_collected::<LargeNonFinalizable>(self.get_allocation_handle());
        let marked_object = make_garbage_collected::<LargeNonFinalizable>(self.get_allocation_handle());
        self.mark_object(marked_object.cast());
        let unmarked_page = BasePage::from_payload_mut(unmarked_object.cast());
        let marked_page = BasePage::from_payload_mut(marked_object.cast());
        let space = unmarked_page.space();
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BaseSpace>, Ptr<BaseSpace>, ()>(c"&space".p(), c"&marked_page->space()".p(), Ptr::to(&mut { space }), Ptr::to(&mut marked_page.space())));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(),
                            205,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        self.start_sweeping();
        // Wait for concurrent sweeping to finish.
        self.wait_for_concurrent_sweeping();
        let hoh = HeapObjectHeader::from_object_mut(marked_object.cast());
        if Heap::from_mut(self.get_heap()).generational_gc_supported() {
            // Check that the marked object is still marked.
            expect_true_2!(
                hoh.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
                c"hoh.IsMarked()",
                215
            );
        } else {
            // Check that the marked object was unmarked.
            expect_false_2!(
                hoh.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
                c"hoh.IsMarked()",
                218
            );
        }
        // The page should not have been removed on the background threads.
        expect_true!(
            self.page_in_backend(unmarked_page),
            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
            c"PageInBackend(unmarked_page)",
            222
        );
        self.finish_sweeping();
        // Check that free list entries are created right away for non-finalizable
        // objects, but not immediately returned to the space's freelist.
        expect_false!(
            self.page_in_backend(unmarked_page),
            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
            c"PageInBackend(unmarked_page)",
            228
        );
        // Check that marked pages are returned to space right away.
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_wrap_iter::<Ptr<BasePage>>(c"space.end()".p(), c"std::find(space.begin(), space.end(), marked_page)".p(), Ptr::to(&mut space.end_mut()), Ptr::to(&mut find_wrap_iter::<_, _, *mut BasePage>(space.begin_mut(), space.end_mut(), marked_page.p()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(),
                    231,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CONCURRENT_SWEEPER_TEST_BACKGROUND_SWEEP_OF_LARGE_PAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_sweeper_test_background_sweep_of_large_page_test_test_info() {
    *CONCURRENT_SWEEPER_TEST_BACKGROUND_SWEEP_OF_LARGE_PAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentSweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"BackgroundSweepOfLargePage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 192)).0), get_type_id_concurrent_sweeper_test(), SuiteApiResolver::<ConcurrentSweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(), 192), SuiteApiResolver::<ConcurrentSweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(), 192), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentSweeperTestBackgroundSweepOfLargePageTest>(TestFactoryImpl::<ConcurrentSweeperTestBackgroundSweepOfLargePageTest>::new_concurrent_sweeper_test_background_sweep_of_large_page_test())).0).release().cast())
    };
}

impl ConcurrentSweeperTestBackgroundSweepOfLargePageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentSweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_SWEEPER_TEST_BACKGROUND_SWEEP_OF_LARGE_PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentSweeperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentSweeperTestBackgroundSweepOfLargePageTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTestDeferredFinalizationOfNormalPageTest {
    pub base: ConcurrentSweeperTest,
}

rt::derives!(ConcurrentSweeperTestDeferredFinalizationOfNormalPageTest, base: ConcurrentSweeperTest);

impl ConcurrentSweeperTestDeferredFinalizationOfNormalPageTest {
    pub unsafe fn test_body(&self) {
        // Finalizable types are left intact by concurrent sweeper.
        rt::object!(pages = SetBasePage::construct());
        rt::scoped!(
            vector<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>,
            objects = vector::<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>::new()
        );
        let mut space: Ptr<BaseSpace> = Ptr::null();
        for _ in 0..NUMBER_OF_OBJECTS {
            let object = make_garbage_collected::<NormalFinalizable>(self.get_allocation_handle());
            objects.push_back_move(object.cast());
            let page = BasePage::from_payload_mut(object.cast());
            pages.insert_copy_2(page.p());
            if space.is_null() {
                space = page.space();
            }
        }
        self.start_sweeping();
        // Wait for concurrent sweeping to finish.
        self.wait_for_concurrent_sweeping();
        // Check that pages are not returned right away.
        let begin = pages.begin_mut();
        let end = pages.end_mut();
        while ne_tree_const_iterator(begin, end) {
            {
                let page = *begin.deref();
                expect_eq_2!(
                    Ptr::to(&mut space.end_mut()),
                    Ptr::to(&mut find_wrap_iter::<_, _, *mut BasePage>(space.begin_mut(), space.end_mut(), page.p())),
                    __wrap_iter<Ptr<Ptr<BasePage>>>,
                    __wrap_iter<Ptr<Ptr<BasePage>>>,
                    c"space->end()",
                    c"std::find(space->begin(), space->end(), page)",
                    c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
                    258
                );
            }
            begin.inc();
        }
        // Check that finalizable objects are left intact in pages.
        expect_false!(
            self.free_list_contains(space, objects.p()),
            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
            c"FreeListContains(*space, objects)",
            261
        );
        // No finalizers have been executed.
        expect_eq!(
            Ptr::to(&mut 0),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
            263
        );
        self.finish_sweeping();
        // Check that finalizable objects are swept and turned into freelist entries.
        self.check_free_list_entries(objects.p());
        // Check that space's freelist contains these entries.
        expect_true!(
            self.free_list_contains(space, objects.p()),
            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
            c"FreeListContains(*space, objects)",
            270
        );
        // Check that finalizers have been executed.
        expect_eq_2!(
            NUMBER_OF_OBJECTS_STATIC.p(),
            G_DESTRUCTOR_CALLCOUNT.p(),
            usize,
            usize,
            c"kNumberOfObjects",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
            272
        );
    }
}

pub static CONCURRENT_SWEEPER_TEST_DEFERRED_FINALIZATION_OF_NORMAL_PAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_sweeper_test_deferred_finalization_of_normal_page_test_test_info() {
    *CONCURRENT_SWEEPER_TEST_DEFERRED_FINALIZATION_OF_NORMAL_PAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentSweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeferredFinalizationOfNormalPage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_concurrent_sweeper_test(), SuiteApiResolver::<ConcurrentSweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(), 234), SuiteApiResolver::<ConcurrentSweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentSweeperTestDeferredFinalizationOfNormalPageTest>(TestFactoryImpl::<ConcurrentSweeperTestDeferredFinalizationOfNormalPageTest>::new_concurrent_sweeper_test_deferred_finalization_of_normal_page_test())).0).release().cast())
    };
}

pub const NUMBER_OF_OBJECTS: usize = 10;

pub static NUMBER_OF_OBJECTS_STATIC: rt::Const<usize> = rt::Const::new(NUMBER_OF_OBJECTS);

impl ConcurrentSweeperTestDeferredFinalizationOfNormalPageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentSweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_SWEEPER_TEST_DEFERRED_FINALIZATION_OF_NORMAL_PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentSweeperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentSweeperTestDeferredFinalizationOfNormalPageTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTestDeferredFinalizationOfLargePageTest {
    pub base: ConcurrentSweeperTest,
}

rt::derives!(ConcurrentSweeperTestDeferredFinalizationOfLargePageTest, base: ConcurrentSweeperTest);

impl ConcurrentSweeperTestDeferredFinalizationOfLargePageTest {
    pub unsafe fn test_body(&self) {
        let object = make_garbage_collected::<LargeFinalizable>(self.get_allocation_handle());
        let page = BasePage::from_payload_mut(object.cast());
        let space = page.space();
        self.start_sweeping();
        // Wait for concurrent sweeping to finish.
        self.wait_for_concurrent_sweeping();
        // Check that the page is not returned to the space.
        expect_eq!(
            Ptr::to(&mut space.end_mut()),
            Ptr::to(&mut find_wrap_iter::<_, _, *mut BasePage>(space.begin_mut(), space.end_mut(), page.p())),
            __wrap_iter<Ptr<Ptr<BasePage>>>,
            __wrap_iter<Ptr<Ptr<BasePage>>>,
            c"space.end()",
            c"std::find(space.begin(), space.end(), page)",
            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
            289
        );
        // Check that no destructors have been executed yet.
        expect_eq!(
            Ptr::to(&mut 0),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
            291
        );
        self.finish_sweeping();
        // Check that the destructor was executed.
        expect_eq!(
            Ptr::to(&mut 1),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
            296
        );
        // Check that page was unmapped.
        expect_false_2!(
            self.page_in_backend(page),
            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
            c"PageInBackend(page)",
            298
        );
    }
}

pub static CONCURRENT_SWEEPER_TEST_DEFERRED_FINALIZATION_OF_LARGE_PAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_sweeper_test_deferred_finalization_of_large_page_test_test_info() {
    *CONCURRENT_SWEEPER_TEST_DEFERRED_FINALIZATION_OF_LARGE_PAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentSweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeferredFinalizationOfLargePage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 275)).0), get_type_id_concurrent_sweeper_test(), SuiteApiResolver::<ConcurrentSweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(), 275), SuiteApiResolver::<ConcurrentSweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(), 275), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentSweeperTestDeferredFinalizationOfLargePageTest>(TestFactoryImpl::<ConcurrentSweeperTestDeferredFinalizationOfLargePageTest>::new_concurrent_sweeper_test_deferred_finalization_of_large_page_test())).0).release().cast())
    };
}

impl ConcurrentSweeperTestDeferredFinalizationOfLargePageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentSweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_SWEEPER_TEST_DEFERRED_FINALIZATION_OF_LARGE_PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentSweeperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentSweeperTestDeferredFinalizationOfLargePageTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTestDestroyLargePageOnMainThreadTest {
    pub base: ConcurrentSweeperTest,
}

rt::derives!(ConcurrentSweeperTestDestroyLargePageOnMainThreadTest, base: ConcurrentSweeperTest);

impl ConcurrentSweeperTestDestroyLargePageOnMainThreadTest {
    pub unsafe fn test_body(&self) {
        // This test fails with TSAN when large pages are destroyed concurrently
        // without proper support by the backend.
        let object = make_garbage_collected::<LargeNonFinalizable>(self.get_allocation_handle());
        let page = BasePage::from_payload_mut(object.cast());
        self.start_sweeping();
        // Allocating another large object should not race here.
        make_garbage_collected::<LargeNonFinalizable>(self.get_allocation_handle());
        // Wait for concurrent sweeping to finish.
        self.wait_for_concurrent_sweeping();
        self.finish_sweeping();
        // Check that page was unmapped.
        expect_false_2!(
            self.page_in_backend(page),
            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
            c"PageInBackend(page)",
            320
        );
    }
}

pub static CONCURRENT_SWEEPER_TEST_DESTROY_LARGE_PAGE_ON_MAIN_THREAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_sweeper_test_destroy_large_page_on_main_thread_test_test_info() {
    *CONCURRENT_SWEEPER_TEST_DESTROY_LARGE_PAGE_ON_MAIN_THREAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentSweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"DestroyLargePageOnMainThread".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 301)).0), get_type_id_concurrent_sweeper_test(), SuiteApiResolver::<ConcurrentSweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(), 301), SuiteApiResolver::<ConcurrentSweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(), 301), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentSweeperTestDestroyLargePageOnMainThreadTest>(TestFactoryImpl::<ConcurrentSweeperTestDestroyLargePageOnMainThreadTest>::new_concurrent_sweeper_test_destroy_large_page_on_main_thread_test())).0).release().cast())
    };
}

impl ConcurrentSweeperTestDestroyLargePageOnMainThreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentSweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_SWEEPER_TEST_DESTROY_LARGE_PAGE_ON_MAIN_THREAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentSweeperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentSweeperTestDestroyLargePageOnMainThreadTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTestIncrementalSweepingTest {
    pub base: ConcurrentSweeperTest,
}

rt::derives!(ConcurrentSweeperTestIncrementalSweepingTest, base: ConcurrentSweeperTest);

impl ConcurrentSweeperTestIncrementalSweepingTest {
    pub unsafe fn test_body(&self) {
        rt::object!(disable_concurrent_sweeper = DisableBackgroundTasksScope::construct(self.get_platform()));
        let _task_runner = rt::scoped(self.get_platform().get_foreground_task_runner(TaskPriority::UserBlocking));
        // Create two unmarked objects.
        make_garbage_collected::<NormalFinalizable>(self.get_allocation_handle());
        make_garbage_collected::<LargeFinalizable>(self.get_allocation_handle());
        // Create two marked objects.
        let marked_normal_object = make_garbage_collected::<NormalFinalizable>(self.get_allocation_handle());
        let marked_large_object = make_garbage_collected::<LargeFinalizable>(self.get_allocation_handle());
        let marked_normal_header = HeapObjectHeader::from_object_mut(marked_normal_object.cast());
        let marked_large_header = HeapObjectHeader::from_object_mut(marked_large_object.cast());
        self.mark_object(marked_normal_object.cast());
        self.mark_object(marked_large_object.cast());
        self.start_sweeping();
        expect_eq!(
            Ptr::to(&mut 0),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
            349
        );
        expect_true!(
            marked_normal_header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
            c"marked_normal_header.IsMarked()",
            350
        );
        // Live large objects are eagerly swept.
        if Heap::from_mut(self.get_heap()).generational_gc_supported() {
            expect_true_2!(
                marked_large_header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
                c"marked_large_header.IsMarked()",
                353
            );
        } else {
            expect_false_2!(
                marked_large_header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
                c"marked_large_header.IsMarked()",
                355
            );
        }
        // Wait for incremental sweeper to finish.
        self.get_platform().run_all_foreground_tasks();
        expect_eq!(
            Ptr::to(&mut 2),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"2u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
            361
        );
        if Heap::from_mut(self.get_heap()).generational_gc_supported() {
            expect_true!(
                marked_normal_header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
                c"marked_normal_header.IsMarked()",
                364
            );
            expect_true_2!(
                marked_large_header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
                c"marked_large_header.IsMarked()",
                365
            );
        } else {
            expect_false!(
                marked_normal_header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
                c"marked_normal_header.IsMarked()",
                367
            );
            expect_false_2!(
                marked_large_header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
                c"marked_large_header.IsMarked()",
                368
            );
        }
        self.finish_sweeping();
    }
}

pub static CONCURRENT_SWEEPER_TEST_INCREMENTAL_SWEEPING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_concurrent_sweeper_test_incremental_sweeping_test_test_info() {
    *CONCURRENT_SWEEPER_TEST_INCREMENTAL_SWEEPING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentSweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"IncrementalSweeping".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 323)).0), get_type_id_concurrent_sweeper_test(), SuiteApiResolver::<ConcurrentSweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(), 323), SuiteApiResolver::<ConcurrentSweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(), 323), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentSweeperTestIncrementalSweepingTest>(TestFactoryImpl::<ConcurrentSweeperTestIncrementalSweepingTest>::new_concurrent_sweeper_test_incremental_sweeping_test())).0).release().cast())
    };
}

impl ConcurrentSweeperTestIncrementalSweepingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentSweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_SWEEPER_TEST_INCREMENTAL_SWEEPING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentSweeperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentSweeperTestIncrementalSweepingTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest {
    pub base: ConcurrentSweeperTest,
}

rt::derives!(ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest, base: ConcurrentSweeperTest);

impl ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest {
    pub unsafe fn test_body(&self) {
        self.precise_gc();
        // First, allocate the full page of finalizable objects.
        let objects_to_allocated: usize = 2302;
        let first_obj = make_garbage_collected::<NormalFinalizable>(self.get_allocation_handle());
        let finalizable_page =
            BasePage::from_inner_address_mut(HeapBase::from_mut(self.get_heap_handle()), first_obj.cast());
        for _ in 1..objects_to_allocated {
            make_garbage_collected::<NormalFinalizable>(self.get_allocation_handle());
        }
        // Then, allocate a new unfinalizable object on a fresh page. We do that so
        // that the sweeper on allocation doesn't allocate a new page.
        let non_finalizable = make_garbage_collected::<NormalNonFinalizable>(self.get_allocation_handle());
        let non_finalizable_page =
            BasePage::from_inner_address_mut(HeapBase::from_mut(self.get_heap_handle()), non_finalizable.cast());
        assert_ne_5!(
            finalizable_page.p(),
            non_finalizable_page.p(),
            c"finalizable_page",
            c"non_finalizable_page",
            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc",
            395
        );
        // Start the GC without sweeping.
        Heap::from_mut(self.get_heap()).collect_garbage(TEST_BODY_CONFIG);
        self.wait_for_concurrent_sweeping();
        // Allocate and sweep.
        let allocated_after_sweeping = make_garbage_collected::<NormalFinalizable>(self.get_allocation_handle());
        // Check that the empty page of finalizable objects was returned.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasePage>, Ptr<BasePage>, ()>(c"finalizable_page".p(), c"NormalPage::FromInnerAddress(&HeapBase::From(GetHeapHandle()), allocated_after_sweeping)".p(), finalizable_page.p(), Ptr::to(&mut BasePage::from_inner_address_mut(HeapBase::from_mut(self.get_heap_handle()), allocated_after_sweeping.cast()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(),
                    412,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CONCURRENT_SWEEPER_TEST_SWEEP_ON_ALLOCATION_RETURN_EMPTY_PAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_sweeper_test_sweep_on_allocation_return_empty_page_test_test_info() {
    *CONCURRENT_SWEEPER_TEST_SWEEP_ON_ALLOCATION_RETURN_EMPTY_PAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentSweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"SweepOnAllocationReturnEmptyPage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 374)).0), get_type_id_concurrent_sweeper_test(), SuiteApiResolver::<ConcurrentSweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(), 374), SuiteApiResolver::<ConcurrentSweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".p(), 374), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest>(TestFactoryImpl::<ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTest>::new_concurrent_sweeper_test_sweep_on_allocation_return_empty_page_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        ConcurrentSweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_SWEEPER_TEST_SWEEP_ON_ALLOCATION_RETURN_EMPTY_PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentSweeperTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentSweeperTestSweepOnAllocationReturnEmptyPageTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
