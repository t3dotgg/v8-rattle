// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/sweeper-unittest.cc

use std::ptr;
use crate::include::cppgc::heap;
use crate::include::cppgc::allocation::{
    Construct, New, NewWithAllocationHandle, make_garbage_collected, make_garbage_collected_4,
    make_garbage_collected_ref,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::heap::{HeapMarkingType, HeapOptions, HeapSweepingType};
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy,
};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::trace_trait::Trace;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::find_wrap_iter;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrSweeperTestAllocationDuringFinalizationIsNotSweptTest, UniquePtrSweeperTestCoalesceFreeListEntriesTest,
    UniquePtrSweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest,
    UniquePtrSweeperTestDiscardingNormalPageMemoryTest, UniquePtrSweeperTestDontSweepMarkedLargeObjectTest,
    UniquePtrSweeperTestDontSweepMarkedNormalObjectTest, UniquePtrSweeperTestLazySweepingDuringAllocationTest,
    UniquePtrSweeperTestLazySweepingNormalPagesTest, UniquePtrSweeperTestSweepDoesNotTriggerRecursiveGCTest,
    UniquePtrSweeperTestSweepMultipleObjectsOnPageTest, UniquePtrSweeperTestSweepMultiplePagesInSingleSpaceTest,
    UniquePtrSweeperTestSweepObjectsOnAllArenasTest, UniquePtrSweeperTestSweepOnAllocationTakeLastFreeListEntryTest,
    UniquePtrSweeperTestSweepUnmarkedLargeObjectTest, UniquePtrSweeperTestSweepUnmarkedNormalObjectTest,
    UniquePtrSweeperTestUnmarkObjectsTest,
    UniquePtrSweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest, allocator, default_delete,
    make_unique, shared_ptr, unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::vector::VectorGCedBasicPersistent240;
use crate::src::base::macros::{round_down_usize, round_up_usize};
use crate::src::heap::cppgc_internal::free_list::FreeListBlock;
use crate::src::heap::cppgc_internal::globals::{ALLOCATION_GRANULARITY, AccessMode, PAGE_SIZE};
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_config::{
    CollectionType, CompactableSpaceHandling, FreeMemoryHandling, GCConfig, IsForcedGC, SweepingConfig,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::NormalPageSpace;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::object_view::ObjectView;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_115_VALUE, SOURCE_LOCATION_IMPL_116_VALUE, SOURCE_LOCATION_IMPL_267_VALUE,
    SOURCE_LOCATION_IMPL_347_VALUE, SOURCE_LOCATION_IMPL_363_VALUE, SOURCE_LOCATION_IMPL_545_VALUE,
    SOURCE_LOCATION_IMPL_606_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_lt_usize_u32, cmp_helper_ne_u8_ptrrtcvoid,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_sweeper_test;
use crate::test_::unittests::heap::cppgc::test_platform::{DisableBackgroundTasksScope, TestPlatform};
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_ptr, cmp_helper_ne_wrap_iter,
    expect_eq, expect_eq_2, expect_false, expect_false_2, expect_false_6, expect_gt_2, expect_true, expect_true_2,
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
pub struct GCed<const SIZE: usize> {
    pub vptr: Ptr<rt::Table>,
    pub array: [i8; SIZE],
}

impl GCed<128> {
    #[inline]
    pub unsafe fn construct(&self) { self.m().vptr = Ptr::new(rt::table!(G_CED_128_VTABLE)); }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(G_CED_128_VTABLE));
        *G_DESTRUCTOR_CALLCOUNT.p().m() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }
}

impl GCed<131072> {
    #[inline]
    pub unsafe fn construct(&self) { self.m().vptr = Ptr::new(rt::table!(G_CED_131072_VTABLE)); }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(G_CED_131072_VTABLE));
        *G_DESTRUCTOR_CALLCOUNT.p().m() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }
}

impl GCed<1> {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(G_CED_1_VTABLE)), array: [0; 1] } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(G_CED_1_VTABLE));
        *G_DESTRUCTOR_CALLCOUNT.p().m() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }
}

impl GCed<240> {
    #[inline]
    pub unsafe fn construct(&self) { self.m().vptr = Ptr::new(rt::table!(G_CED_240_VTABLE)); }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(G_CED_240_VTABLE));
        *G_DESTRUCTOR_CALLCOUNT.p().m() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }
}

impl GCed<256> {
    #[inline]
    pub unsafe fn construct(&self) { self.m().vptr = Ptr::new(rt::table!(G_CED_256_VTABLE)); }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(G_CED_256_VTABLE));
        *G_DESTRUCTOR_CALLCOUNT.p().m() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }
}

impl GCed<32> {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(G_CED_32_VTABLE)), array: [0; 32] } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(G_CED_32_VTABLE));
        *G_DESTRUCTOR_CALLCOUNT.p().m() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }
}

impl GCed<64> {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(G_CED_64_VTABLE)), array: [0; 64] } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(G_CED_64_VTABLE));
        *G_DESTRUCTOR_CALLCOUNT.p().m() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }
}

impl GCed<8> {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(G_CED_8_VTABLE)), array: [0; 8] } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(G_CED_8_VTABLE));
        *G_DESTRUCTOR_CALLCOUNT.p().m() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }
}

rt::forward!(GCed<128> as Construct: construct(&self) = Self::construct);
rt::forward!(GCed<131072> as Construct: construct(&self) = Self::construct);
rt::forward!(GCed<1> as New: new() -> Self = Self::new);
rt::forward!(GCed<240> as Construct: construct(&self) = Self::construct);
rt::forward!(GCed<256> as Construct: construct(&self) = Self::construct);
rt::forward!(GCed<32> as New: new() -> Self = Self::new);
rt::forward!(GCed<64> as New: new() -> Self = Self::new);
rt::forward!(GCed<8> as New: new() -> Self = Self::new);

impl<const SIZE: usize> GCed<SIZE> {
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<GCedVtable<SIZE>>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn trace(&self, p1: Ptr<Visitor>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedVtable<const SIZE: usize> {
    pub destroy: unsafe fn(*mut GCed<SIZE>),
    pub delete: unsafe fn(*mut GCed<SIZE>),
    pub trace: unsafe fn(*const GCed<SIZE>, *mut Visitor),
}

pub static G_CED_128_VTABLE: rt::Const<(rt::VTable<GCedVtable<128>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedVtable::<128> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<GCed<128>>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
    },
},));

rt::derives!([const SIZE: usize] GCed<SIZE> as GarbageCollected<GCed<SIZE>>);

pub static G_CED_131072_VTABLE: rt::Const<(rt::VTable<GCedVtable<131072>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedVtable::<131072> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<GCed<131072>>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
    },
},));

pub static G_CED_1_VTABLE: rt::Const<(rt::VTable<GCedVtable<1>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedVtable::<1> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<GCed<1>>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
    },
},));

pub static G_CED_240_VTABLE: rt::Const<(rt::VTable<GCedVtable<240>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedVtable::<240> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<GCed<240>>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
    },
},));

pub static G_CED_256_VTABLE: rt::Const<(rt::VTable<GCedVtable<256>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedVtable::<256> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<GCed<256>>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
    },
},));

pub static G_CED_32_VTABLE: rt::Const<(rt::VTable<GCedVtable<32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedVtable::<32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<GCed<32>>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
    },
},));

pub static G_CED_64_VTABLE: rt::Const<(rt::VTable<GCedVtable<64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedVtable::<64> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<GCed<64>>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
    },
},));

pub static G_CED_8_VTABLE: rt::Const<(rt::VTable<GCedVtable<8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedVtable::<8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<GCed<8>>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
    },
},));

impl<const SIZE: usize> Trace for GCed<SIZE> {
    #[inline(always)]
    unsafe fn trace(&self, p1: Ptr<Visitor>) { GCed::<SIZE>::trace(self, p1) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest {
    pub base: TestWithHeap,
}

rt::derives!(SweeperTest, base: TestWithHeap);

impl SweeperTest {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SWEEPER_TEST_VTABLE));
        *G_DESTRUCTOR_CALLCOUNT.p().m() = 0;
    }

    #[inline]
    pub unsafe fn sweep(&self) {
        let heap = Heap::from_mut(self.get_heap());
        self.reset_linear_allocation_buffers();
        let sweeper = heap.sweeper_mut();
        // Pretend do finish marking as StatsCollector verifies that Notify*
        // methods are called in the right order.
        heap.stats_collector().notify_marking_started(
            CollectionType::Major,
            HeapMarkingType::Atomic,
            IsForcedGC::NotForced,
        );
        heap.stats_collector().notify_marking_completed(0);
        let sweeping_config = SweepingConfig {
            sweeping_type: HeapSweepingType::Atomic,
            compactable_space_handling: CompactableSpaceHandling::Sweep,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
        };
        sweeper.start(sweeping_config);
        sweeper.finish_if_running();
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

    #[inline]
    pub unsafe fn get_backend(&self) -> Ptr<PageBackend> { Heap::from_mut(self.get_heap()).page_backend_mut() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestVtable {
    pub destroy: unsafe fn(*mut SweeperTest),
    pub delete: unsafe fn(*mut SweeperTest),
    pub set_up: unsafe fn(*mut SweeperTest),
    pub tear_down: unsafe fn(*mut SweeperTest),
    pub test_body: unsafe fn(*mut SweeperTest),
    pub setup: unsafe fn(*mut SweeperTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_VTABLE: rt::Const<(rt::VTable<SweeperTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SweeperTestVtable {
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
pub struct SweeperTestSweepUnmarkedNormalObjectTest {
    pub base: SweeperTest,
}

rt::derives!(SweeperTestSweepUnmarkedNormalObjectTest, base: SweeperTest);

impl SweeperTestSweepUnmarkedNormalObjectTest {
    pub unsafe fn test_body(&self) {
        make_garbage_collected::<GCed<8>>(self.get_allocation_handle());
        expect_eq!(
            Ptr::to(&mut 0),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            82
        );
        self.sweep();
        expect_eq_2!(
            Ptr::to(&mut 1),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            86
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"SweepUnmarkedNormalObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 76)).0), get_type_id_sweeper_test(), SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 76), SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 76), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSweeperTestSweepUnmarkedNormalObjectTest>(TestFactoryImpl::<SweeperTestSweepUnmarkedNormalObjectTest>::new_sweeper_test_sweep_unmarked_normal_object_test())).0).release().cast())
    };
}

impl SweeperTestSweepUnmarkedNormalObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWEEPER_TEST_SWEEP_UNMARKED_NORMAL_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SweeperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepUnmarkedNormalObjectTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestSweepUnmarkedNormalObjectTest),
    pub delete: unsafe fn(*mut SweeperTestSweepUnmarkedNormalObjectTest),
    pub set_up: unsafe fn(*mut SweeperTestSweepUnmarkedNormalObjectTest),
    pub tear_down: unsafe fn(*mut SweeperTestSweepUnmarkedNormalObjectTest),
    pub test_body: unsafe fn(*mut SweeperTestSweepUnmarkedNormalObjectTest),
    pub setup: unsafe fn(*mut SweeperTestSweepUnmarkedNormalObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_SWEEP_UNMARKED_NORMAL_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestSweepUnmarkedNormalObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SweeperTestSweepUnmarkedNormalObjectTestVtable {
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
pub struct SweeperTestDontSweepMarkedNormalObjectTest {
    pub base: SweeperTest,
}

rt::derives!(SweeperTestDontSweepMarkedNormalObjectTest, base: SweeperTest);

impl SweeperTestDontSweepMarkedNormalObjectTest {
    pub unsafe fn test_body(&self) {
        let object = make_garbage_collected::<GCed<8>>(self.get_allocation_handle());
        self.mark_object(object.cast());
        let page = BasePage::from_payload_mut(object.cast());
        let space = page.space();
        expect_eq!(
            Ptr::to(&mut 0),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            98
        );
        self.sweep();
        expect_eq!(
            Ptr::to(&mut 0),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            102
        );
        // Check that page is returned back to the space.
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_wrap_iter::<Ptr<BasePage>>(c"space.end()".p(), c"std::find(space.begin(), space.end(), page)".p(), Ptr::to(&mut space.end_mut()), Ptr::to(&mut find_wrap_iter::<_, _, *mut BasePage>(space.begin_mut(), space.end_mut(), page.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(),
                        104,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_u8_ptrrtcvoid(c"nullptr".p(), c"GetBackend()->Lookup(reinterpret_cast<Address>(object))".p(), Ptr::to(&mut Ptr::null()), Ptr::to(&mut self.get_backend().lookup(object.cast()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(),
                    105,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SWEEPER_TEST_DONT_SWEEP_MARKED_NORMAL_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_dont_sweep_marked_normal_object_test_test_info() {
    *SWEEPER_TEST_DONT_SWEEP_MARKED_NORMAL_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"DontSweepMarkedNormalObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 89)).0), get_type_id_sweeper_test(), SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 89), SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 89), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSweeperTestDontSweepMarkedNormalObjectTest>(TestFactoryImpl::<SweeperTestDontSweepMarkedNormalObjectTest>::new_sweeper_test_dont_sweep_marked_normal_object_test())).0).release().cast())
    };
}

impl SweeperTestDontSweepMarkedNormalObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWEEPER_TEST_DONT_SWEEP_MARKED_NORMAL_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SweeperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestDontSweepMarkedNormalObjectTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestDontSweepMarkedNormalObjectTest),
    pub delete: unsafe fn(*mut SweeperTestDontSweepMarkedNormalObjectTest),
    pub set_up: unsafe fn(*mut SweeperTestDontSweepMarkedNormalObjectTest),
    pub tear_down: unsafe fn(*mut SweeperTestDontSweepMarkedNormalObjectTest),
    pub test_body: unsafe fn(*mut SweeperTestDontSweepMarkedNormalObjectTest),
    pub setup: unsafe fn(*mut SweeperTestDontSweepMarkedNormalObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_DONT_SWEEP_MARKED_NORMAL_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestDontSweepMarkedNormalObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SweeperTestDontSweepMarkedNormalObjectTestVtable {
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
pub struct SweeperTestSweepUnmarkedLargeObjectTest {
    pub base: SweeperTest,
}

rt::derives!(SweeperTestSweepUnmarkedLargeObjectTest, base: SweeperTest);

impl SweeperTestSweepUnmarkedLargeObjectTest {
    pub unsafe fn test_body(&self) {
        let object = make_garbage_collected::<GCed<131072>>(self.get_allocation_handle());
        let page = BasePage::from_payload_mut(object.cast());
        let space = page.space();
        expect_eq!(
            Ptr::to(&mut 0),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            116
        );
        self.sweep();
        expect_eq!(
            Ptr::to(&mut 1),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            120
        );
        // Check that page is gone.
        expect_eq!(
            Ptr::to(&mut space.end_mut()),
            Ptr::to(&mut find_wrap_iter::<_, _, *mut BasePage>(space.begin_mut(), space.end_mut(), page.p())),
            __wrap_iter<Ptr<Ptr<BasePage>>>,
            __wrap_iter<Ptr<Ptr<BasePage>>>,
            c"space.end()",
            c"std::find(space.begin(), space.end(), page)",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            122
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid_u8(c"nullptr".p(), c"GetBackend()->Lookup(reinterpret_cast<Address>(object))".p(), Ptr::null(), self.get_backend().lookup(object.cast())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(),
                    123,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SWEEPER_TEST_SWEEP_UNMARKED_LARGE_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_sweep_unmarked_large_object_test_test_info() {
    *SWEEPER_TEST_SWEEP_UNMARKED_LARGE_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"SweepUnmarkedLargeObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 108)).0), get_type_id_sweeper_test(), SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 108), SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 108), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSweeperTestSweepUnmarkedLargeObjectTest>(TestFactoryImpl::<SweeperTestSweepUnmarkedLargeObjectTest>::new_sweeper_test_sweep_unmarked_large_object_test())).0).release().cast())
    };
}

impl SweeperTestSweepUnmarkedLargeObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWEEPER_TEST_SWEEP_UNMARKED_LARGE_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SweeperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepUnmarkedLargeObjectTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestSweepUnmarkedLargeObjectTest),
    pub delete: unsafe fn(*mut SweeperTestSweepUnmarkedLargeObjectTest),
    pub set_up: unsafe fn(*mut SweeperTestSweepUnmarkedLargeObjectTest),
    pub tear_down: unsafe fn(*mut SweeperTestSweepUnmarkedLargeObjectTest),
    pub test_body: unsafe fn(*mut SweeperTestSweepUnmarkedLargeObjectTest),
    pub setup: unsafe fn(*mut SweeperTestSweepUnmarkedLargeObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_SWEEP_UNMARKED_LARGE_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestSweepUnmarkedLargeObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SweeperTestSweepUnmarkedLargeObjectTestVtable {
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
pub struct SweeperTestDontSweepMarkedLargeObjectTest {
    pub base: SweeperTest,
}

rt::derives!(SweeperTestDontSweepMarkedLargeObjectTest, base: SweeperTest);

impl SweeperTestDontSweepMarkedLargeObjectTest {
    pub unsafe fn test_body(&self) {
        let object = make_garbage_collected::<GCed<131072>>(self.get_allocation_handle());
        self.mark_object(object.cast());
        let page = BasePage::from_payload_mut(object.cast());
        let space = page.space();
        expect_eq!(
            Ptr::to(&mut 0),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            135
        );
        self.sweep();
        expect_eq!(
            Ptr::to(&mut 0),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            139
        );
        // Check that page is returned back to the space.
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_wrap_iter::<Ptr<BasePage>>(c"space.end()".p(), c"std::find(space.begin(), space.end(), page)".p(), Ptr::to(&mut space.end_mut()), Ptr::to(&mut find_wrap_iter::<_, _, *mut BasePage>(space.begin_mut(), space.end_mut(), page.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(),
                        141,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_u8_ptrrtcvoid(c"nullptr".p(), c"GetBackend()->Lookup(reinterpret_cast<Address>(object))".p(), Ptr::to(&mut Ptr::null()), Ptr::to(&mut self.get_backend().lookup(object.cast()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(),
                    142,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SWEEPER_TEST_DONT_SWEEP_MARKED_LARGE_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_dont_sweep_marked_large_object_test_test_info() {
    *SWEEPER_TEST_DONT_SWEEP_MARKED_LARGE_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"DontSweepMarkedLargeObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 126)).0), get_type_id_sweeper_test(), SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 126), SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 126), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSweeperTestDontSweepMarkedLargeObjectTest>(TestFactoryImpl::<SweeperTestDontSweepMarkedLargeObjectTest>::new_sweeper_test_dont_sweep_marked_large_object_test())).0).release().cast())
    };
}

impl SweeperTestDontSweepMarkedLargeObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWEEPER_TEST_DONT_SWEEP_MARKED_LARGE_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SweeperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestDontSweepMarkedLargeObjectTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestDontSweepMarkedLargeObjectTest),
    pub delete: unsafe fn(*mut SweeperTestDontSweepMarkedLargeObjectTest),
    pub set_up: unsafe fn(*mut SweeperTestDontSweepMarkedLargeObjectTest),
    pub tear_down: unsafe fn(*mut SweeperTestDontSweepMarkedLargeObjectTest),
    pub test_body: unsafe fn(*mut SweeperTestDontSweepMarkedLargeObjectTest),
    pub setup: unsafe fn(*mut SweeperTestDontSweepMarkedLargeObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_DONT_SWEEP_MARKED_LARGE_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestDontSweepMarkedLargeObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SweeperTestDontSweepMarkedLargeObjectTestVtable {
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
pub struct SweeperTestSweepMultipleObjectsOnPageTest {
    pub base: SweeperTest,
}

rt::derives!(SweeperTestSweepMultipleObjectsOnPageTest, base: SweeperTest);

impl SweeperTestSweepMultipleObjectsOnPageTest {
    pub unsafe fn test_body(&self) {
        let number_of_objects: usize = 5373;
        for _ in 0..number_of_objects {
            make_garbage_collected::<GCed<8>>(self.get_allocation_handle());
        }
        expect_eq!(
            Ptr::to(&mut 0),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            155
        );
        self.sweep();
        expect_eq_2!(
            number_of_objects.p(),
            G_DESTRUCTOR_CALLCOUNT.p(),
            usize,
            usize,
            c"kNumberOfObjects",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            159
        );
    }
}

pub static SWEEPER_TEST_SWEEP_MULTIPLE_OBJECTS_ON_PAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_sweep_multiple_objects_on_page_test_test_info() {
    *SWEEPER_TEST_SWEEP_MULTIPLE_OBJECTS_ON_PAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"SweepMultipleObjectsOnPage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 145)).0), get_type_id_sweeper_test(), SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 145), SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 145), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSweeperTestSweepMultipleObjectsOnPageTest>(TestFactoryImpl::<SweeperTestSweepMultipleObjectsOnPageTest>::new_sweeper_test_sweep_multiple_objects_on_page_test())).0).release().cast())
    };
}

impl SweeperTestSweepMultipleObjectsOnPageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWEEPER_TEST_SWEEP_MULTIPLE_OBJECTS_ON_PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SweeperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepMultipleObjectsOnPageTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestSweepMultipleObjectsOnPageTest),
    pub delete: unsafe fn(*mut SweeperTestSweepMultipleObjectsOnPageTest),
    pub set_up: unsafe fn(*mut SweeperTestSweepMultipleObjectsOnPageTest),
    pub tear_down: unsafe fn(*mut SweeperTestSweepMultipleObjectsOnPageTest),
    pub test_body: unsafe fn(*mut SweeperTestSweepMultipleObjectsOnPageTest),
    pub setup: unsafe fn(*mut SweeperTestSweepMultipleObjectsOnPageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_SWEEP_MULTIPLE_OBJECTS_ON_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestSweepMultipleObjectsOnPageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SweeperTestSweepMultipleObjectsOnPageTestVtable {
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
pub struct SweeperTestSweepObjectsOnAllArenasTest {
    pub base: SweeperTest,
}

rt::derives!(SweeperTestSweepObjectsOnAllArenasTest, base: SweeperTest);

impl SweeperTestSweepObjectsOnAllArenasTest {
    pub unsafe fn test_body(&self) {
        make_garbage_collected::<GCed<1>>(self.get_allocation_handle());
        make_garbage_collected::<GCed<32>>(self.get_allocation_handle());
        make_garbage_collected::<GCed<64>>(self.get_allocation_handle());
        make_garbage_collected::<GCed<128>>(self.get_allocation_handle());
        make_garbage_collected::<GCed<131072>>(self.get_allocation_handle());
        expect_eq!(
            Ptr::to(&mut 0),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            170
        );
        self.sweep();
        expect_eq_2!(
            Ptr::to(&mut 5),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"5u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            174
        );
    }
}

pub static SWEEPER_TEST_SWEEP_OBJECTS_ON_ALL_ARENAS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_sweep_objects_on_all_arenas_test_test_info() {
    *SWEEPER_TEST_SWEEP_OBJECTS_ON_ALL_ARENAS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"SweepObjectsOnAllArenas".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 162)).0), get_type_id_sweeper_test(), SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 162), SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 162), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSweeperTestSweepObjectsOnAllArenasTest>(TestFactoryImpl::<SweeperTestSweepObjectsOnAllArenasTest>::new_sweeper_test_sweep_objects_on_all_arenas_test())).0).release().cast())
    };
}

impl SweeperTestSweepObjectsOnAllArenasTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWEEPER_TEST_SWEEP_OBJECTS_ON_ALL_ARENAS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SweeperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepObjectsOnAllArenasTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestSweepObjectsOnAllArenasTest),
    pub delete: unsafe fn(*mut SweeperTestSweepObjectsOnAllArenasTest),
    pub set_up: unsafe fn(*mut SweeperTestSweepObjectsOnAllArenasTest),
    pub tear_down: unsafe fn(*mut SweeperTestSweepObjectsOnAllArenasTest),
    pub test_body: unsafe fn(*mut SweeperTestSweepObjectsOnAllArenasTest),
    pub setup: unsafe fn(*mut SweeperTestSweepObjectsOnAllArenasTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_SWEEP_OBJECTS_ON_ALL_ARENAS_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestSweepObjectsOnAllArenasTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SweeperTestSweepObjectsOnAllArenasTestVtable {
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
pub struct SweeperTestSweepMultiplePagesInSingleSpaceTest {
    pub base: SweeperTest,
}

rt::derives!(SweeperTestSweepMultiplePagesInSingleSpaceTest, base: SweeperTest);

impl SweeperTestSweepMultiplePagesInSingleSpaceTest {
    pub unsafe fn test_body(&self) {
        make_garbage_collected::<GCed<131072>>(self.get_allocation_handle());
        make_garbage_collected::<GCed<131072>>(self.get_allocation_handle());
        make_garbage_collected::<GCed<131072>>(self.get_allocation_handle());
        expect_eq!(
            Ptr::to(&mut 0),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            185
        );
        self.sweep();
        expect_eq_2!(
            Ptr::to(&mut 3),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"3u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            189
        );
    }
}

pub static SWEEPER_TEST_SWEEP_MULTIPLE_PAGES_IN_SINGLE_SPACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_sweeper_test_sweep_multiple_pages_in_single_space_test_test_info() {
    *SWEEPER_TEST_SWEEP_MULTIPLE_PAGES_IN_SINGLE_SPACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"SweepMultiplePagesInSingleSpace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 177)).0), get_type_id_sweeper_test(), SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 177), SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 177), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSweeperTestSweepMultiplePagesInSingleSpaceTest>(TestFactoryImpl::<SweeperTestSweepMultiplePagesInSingleSpaceTest>::new_sweeper_test_sweep_multiple_pages_in_single_space_test())).0).release().cast())
    };
}

impl SweeperTestSweepMultiplePagesInSingleSpaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWEEPER_TEST_SWEEP_MULTIPLE_PAGES_IN_SINGLE_SPACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SweeperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepMultiplePagesInSingleSpaceTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestSweepMultiplePagesInSingleSpaceTest),
    pub delete: unsafe fn(*mut SweeperTestSweepMultiplePagesInSingleSpaceTest),
    pub set_up: unsafe fn(*mut SweeperTestSweepMultiplePagesInSingleSpaceTest),
    pub tear_down: unsafe fn(*mut SweeperTestSweepMultiplePagesInSingleSpaceTest),
    pub test_body: unsafe fn(*mut SweeperTestSweepMultiplePagesInSingleSpaceTest),
    pub setup: unsafe fn(*mut SweeperTestSweepMultiplePagesInSingleSpaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_SWEEP_MULTIPLE_PAGES_IN_SINGLE_SPACE_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestSweepMultiplePagesInSingleSpaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SweeperTestSweepMultiplePagesInSingleSpaceTestVtable {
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
pub struct SweeperTestCoalesceFreeListEntriesTest {
    pub base: SweeperTest,
}

rt::derives!(SweeperTestCoalesceFreeListEntriesTest, base: SweeperTest);

impl SweeperTestCoalesceFreeListEntriesTest {
    pub unsafe fn test_body(&self) {
        let object1 = make_garbage_collected::<GCed<32>>(self.get_allocation_handle());
        let object2 = make_garbage_collected::<GCed<32>>(self.get_allocation_handle());
        let object3 = make_garbage_collected::<GCed<32>>(self.get_allocation_handle());
        let object4 = make_garbage_collected::<GCed<32>>(self.get_allocation_handle());
        self.mark_object(object1.cast());
        self.mark_object(object4.cast());
        let object2_start = HeapObjectHeader::from_object_mut(object2.cast()).cast::<u8>();
        let object3_end = HeapObjectHeader::from_object_mut(object3.cast())
            .cast::<u8>()
            .add(HeapObjectHeader::from_object_mut(object3.cast()).allocated_size::<{ AccessMode::NonAtomic as u8 }>());
        let page = BasePage::from_payload_mut(object2.cast());
        let freelist = NormalPageSpace::from_mut(page.space()).free_list_mut();
        let coalesced_block =
            FreeListBlock { address: object2_start.cast(), size: rt::ptr_diff(object3_end, object2_start) as usize };
        expect_eq!(
            Ptr::to(&mut 0),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            216
        );
        expect_false!(
            freelist.contains_for_testing(coalesced_block),
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            c"freelist.ContainsForTesting(coalesced_block)",
            217
        );
        self.sweep();
        expect_eq!(
            Ptr::to(&mut 2),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"2u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            221
        );
        expect_true_2!(
            freelist.contains_for_testing(coalesced_block),
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            c"freelist.ContainsForTesting(coalesced_block)",
            222
        );
    }
}

pub static SWEEPER_TEST_COALESCE_FREE_LIST_ENTRIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_coalesce_free_list_entries_test_test_info() {
    *SWEEPER_TEST_COALESCE_FREE_LIST_ENTRIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"CoalesceFreeListEntries".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 192)).0), get_type_id_sweeper_test(), SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 192), SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 192), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSweeperTestCoalesceFreeListEntriesTest>(TestFactoryImpl::<SweeperTestCoalesceFreeListEntriesTest>::new_sweeper_test_coalesce_free_list_entries_test())).0).release().cast())
    };
}

impl SweeperTestCoalesceFreeListEntriesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWEEPER_TEST_COALESCE_FREE_LIST_ENTRIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SweeperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestCoalesceFreeListEntriesTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestCoalesceFreeListEntriesTest),
    pub delete: unsafe fn(*mut SweeperTestCoalesceFreeListEntriesTest),
    pub set_up: unsafe fn(*mut SweeperTestCoalesceFreeListEntriesTest),
    pub tear_down: unsafe fn(*mut SweeperTestCoalesceFreeListEntriesTest),
    pub test_body: unsafe fn(*mut SweeperTestCoalesceFreeListEntriesTest),
    pub setup: unsafe fn(*mut SweeperTestCoalesceFreeListEntriesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_COALESCE_FREE_LIST_ENTRIES_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestCoalesceFreeListEntriesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SweeperTestCoalesceFreeListEntriesTestVtable {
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
pub struct GCInDestructor {
    pub heap: Ptr<Heap>,
}

impl GCInDestructor {
    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>) -> Self { Self { heap } }

    #[inline]
    pub unsafe fn destroy(&self) {
        // Instead of directly calling GC, allocations should be supported here as
        // well.
        self.heap.collect_garbage(GCConfig::conservative_atomic_config());
    }
}

rt::forward!(GCInDestructor as NewWithAllocationHandle<Ptr<Heap>>: new(heap: Ptr<Heap>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepDoesNotTriggerRecursiveGCTest {
    pub base: SweeperTest,
}

rt::derives!(SweeperTestSweepDoesNotTriggerRecursiveGCTest, base: SweeperTest);

impl SweeperTestSweepDoesNotTriggerRecursiveGCTest {
    pub unsafe fn test_body(&self) {
        let mut internal_heap = Heap::from_mut(self.get_heap());
        let saved_epoch = internal_heap.epoch();
        make_garbage_collected_ref::<GCInDestructor, _>(self.get_allocation_handle(), internal_heap.p());
        self.precise_gc();
        expect_eq_2!(
            Ptr::to(&mut saved_epoch.wrapping_add(1)),
            Ptr::to(&mut internal_heap.epoch()),
            usize,
            usize,
            c"saved_epoch + 1",
            c"internal_heap->epoch()",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            248
        );
    }
}

pub static SWEEPER_TEST_SWEEP_DOES_NOT_TRIGGER_RECURSIVE_GC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_sweeper_test_sweep_does_not_trigger_recursive_gc_test_test_info() {
    *SWEEPER_TEST_SWEEP_DOES_NOT_TRIGGER_RECURSIVE_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"SweepDoesNotTriggerRecursiveGC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 243)).0), get_type_id_sweeper_test(), SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 243), SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 243), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSweeperTestSweepDoesNotTriggerRecursiveGCTest>(TestFactoryImpl::<SweeperTestSweepDoesNotTriggerRecursiveGCTest>::new_sweeper_test_sweep_does_not_trigger_recursive_gc_test())).0).release().cast())
    };
}

impl SweeperTestSweepDoesNotTriggerRecursiveGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWEEPER_TEST_SWEEP_DOES_NOT_TRIGGER_RECURSIVE_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SweeperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepDoesNotTriggerRecursiveGCTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestSweepDoesNotTriggerRecursiveGCTest),
    pub delete: unsafe fn(*mut SweeperTestSweepDoesNotTriggerRecursiveGCTest),
    pub set_up: unsafe fn(*mut SweeperTestSweepDoesNotTriggerRecursiveGCTest),
    pub tear_down: unsafe fn(*mut SweeperTestSweepDoesNotTriggerRecursiveGCTest),
    pub test_body: unsafe fn(*mut SweeperTestSweepDoesNotTriggerRecursiveGCTest),
    pub setup: unsafe fn(*mut SweeperTestSweepDoesNotTriggerRecursiveGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_SWEEP_DOES_NOT_TRIGGER_RECURSIVE_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestSweepDoesNotTriggerRecursiveGCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SweeperTestSweepDoesNotTriggerRecursiveGCTestVtable {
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
pub struct SweeperTestUnmarkObjectsTest {
    pub base: SweeperTest,
}

rt::derives!(SweeperTestUnmarkObjectsTest, base: SweeperTest);

impl SweeperTestUnmarkObjectsTest {
    pub unsafe fn test_body(&self) {
        let normal_object = make_garbage_collected::<GCed<32>>(self.get_allocation_handle());
        let large_object = make_garbage_collected::<GCed<131072>>(self.get_allocation_handle());
        let normal_object_header = HeapObjectHeader::from_object_mut(normal_object.cast());
        let large_object_header = HeapObjectHeader::from_object_mut(large_object.cast());
        self.mark_object(normal_object.cast());
        self.mark_object(large_object.cast());
        expect_true!(
            normal_object_header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            c"normal_object_header.IsMarked()",
            263
        );
        expect_true!(
            large_object_header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            c"large_object_header.IsMarked()",
            264
        );
        self.sweep();
        if Heap::from_mut(self.get_heap()).generational_gc_supported() {
            expect_true!(
                normal_object_header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
                c"normal_object_header.IsMarked()",
                269
            );
            expect_true_2!(
                large_object_header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
                c"large_object_header.IsMarked()",
                270
            );
        } else {
            expect_false!(
                normal_object_header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
                c"normal_object_header.IsMarked()",
                272
            );
            expect_false_2!(
                large_object_header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
                c"large_object_header.IsMarked()",
                273
            );
        }
    }
}

pub static SWEEPER_TEST_UNMARK_OBJECTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_unmark_objects_test_test_info() {
    *SWEEPER_TEST_UNMARK_OBJECTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SweeperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"UnmarkObjects".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    251,
                ))
                .0,
            ),
            get_type_id_sweeper_test(),
            SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(),
                251,
            ),
            SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(),
                251,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSweeperTestUnmarkObjectsTest>(
                    TestFactoryImpl::<SweeperTestUnmarkObjectsTest>::new_sweeper_test_unmark_objects_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SweeperTestUnmarkObjectsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SWEEPER_TEST_UNMARK_OBJECTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SweeperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestUnmarkObjectsTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestUnmarkObjectsTest),
    pub delete: unsafe fn(*mut SweeperTestUnmarkObjectsTest),
    pub set_up: unsafe fn(*mut SweeperTestUnmarkObjectsTest),
    pub tear_down: unsafe fn(*mut SweeperTestUnmarkObjectsTest),
    pub test_body: unsafe fn(*mut SweeperTestUnmarkObjectsTest),
    pub setup: unsafe fn(*mut SweeperTestUnmarkObjectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_UNMARK_OBJECTS_TEST_VTABLE: rt::Const<(rt::VTable<SweeperTestUnmarkObjectsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SweeperTestUnmarkObjectsTestVtable {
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
pub struct SweeperTestLazySweepingDuringAllocationTest {
    pub base: SweeperTest,
}

rt::derives!(SweeperTestLazySweepingDuringAllocationTest, base: SweeperTest);

impl SweeperTestLazySweepingDuringAllocationTest {
    pub unsafe fn test_body(&self) {
        // The test allocates objects in such a way that the object with its header is
        // power of two. This is to make sure that if there is some padding at the end
        // of the page, it will go to a different freelist bucket. To get that,
        // subtract vptr and object-header-size from a power-of-two.
        // This test expects each page contain at least 2 objects.
        rt::dcheck!(2 < OBJECTS_PER_PAGE);
        self.precise_gc();
        rt::scoped!(VectorGCedBasicPersistent240, first_page = VectorGCedBasicPersistent240::new());
        {
            rt::object!(
                t = BasicPersistent::<GCed<240>, StrongPersistentPolicy>::construct_240(
                    make_garbage_collected::<GCed<240>>(self.get_allocation_handle()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_545_VALUE.p() })
                )
            );
            first_page.push_back_move_6(t);
        }
        let expected_address_on_first_page = make_garbage_collected::<GCed<240>>(self.get_allocation_handle());
        for _ in 2..OBJECTS_PER_PAGE {
            rt::object!(
                t = BasicPersistent::<GCed<240>, StrongPersistentPolicy>::construct_240(
                    make_garbage_collected::<GCed<240>>(self.get_allocation_handle()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_115_VALUE.p() })
                )
            );
            first_page.push_back_move_6(t);
        }
        rt::scoped!(VectorGCedBasicPersistent240, second_page = VectorGCedBasicPersistent240::new());
        {
            rt::object!(
                t = BasicPersistent::<GCed<240>, StrongPersistentPolicy>::construct_240(
                    make_garbage_collected::<GCed<240>>(self.get_allocation_handle()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_363_VALUE.p() })
                )
            );
            second_page.push_back_move_6(t);
        }
        let expected_address_on_second_page = make_garbage_collected::<GCed<240>>(self.get_allocation_handle());
        for _ in 2..OBJECTS_PER_PAGE {
            rt::object!(
                t = BasicPersistent::<GCed<240>, StrongPersistentPolicy>::construct_240(
                    make_garbage_collected::<GCed<240>>(self.get_allocation_handle()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_267_VALUE.p() })
                )
            );
            second_page.push_back_move_6(t);
        }
        rt::object!(
            no_concurrent_sweep_scope =
                DisableBackgroundTasksScope::construct(rt::scoped(self.get_platform_handle()).0.get())
        );
        *G_DESTRUCTOR_CALLCOUNT.p().m() = 0;
        Heap::from_mut(self.get_heap()).collect_garbage(TEST_BODY_CONFIG);
        // Incremental sweeping is active and the space should have two pages with
        // no room for an additional GCedObject. Allocating a new GCedObject should
        // trigger sweeping. All objects other than the 2nd object on each page are
        // marked. Lazy sweeping on allocation should reclaim the object on one of
        // the pages and reuse its memory. The object on the other page should remain
        // un-reclaimed. To confirm: the newly object will be allcoated at one of the
        // expected addresses and the GCedObject destructor is only called once.
        let new_object1 = make_garbage_collected::<GCed<240>>(self.get_allocation_handle());
        expect_eq!(
            Ptr::to(&mut 1),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            328
        );
        expect_true!(
            new_object1 == expected_address_on_first_page || new_object1 == expected_address_on_second_page,
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            c"(new_object1 == expected_address_on_first_page) || (new_object1 == expected_address_on_second_page)",
            330
        );
        // Allocating again should reclaim the other unmarked object and reuse its
        // memory. The destructor will be called again and the new object will be
        // allocated in one of the expected addresses but not the same one as before.
        let new_object2 = make_garbage_collected::<GCed<240>>(self.get_allocation_handle());
        expect_eq!(
            Ptr::to(&mut 2),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"2u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            336
        );
        expect_true!(
            new_object2 == expected_address_on_first_page || new_object2 == expected_address_on_second_page,
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            c"(new_object2 == expected_address_on_first_page) || (new_object2 == expected_address_on_second_page)",
            338
        );
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_ptr::<GCed<240>>(c"new_object1".p(), c"new_object2".p(), new_object1.p(), new_object2.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(),
                    339,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SWEEPER_TEST_LAZY_SWEEPING_DURING_ALLOCATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_lazy_sweeping_during_allocation_test_test_info() {
    *SWEEPER_TEST_LAZY_SWEEPING_DURING_ALLOCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"LazySweepingDuringAllocation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 277)).0), get_type_id_sweeper_test(), SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 277), SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 277), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSweeperTestLazySweepingDuringAllocationTest>(TestFactoryImpl::<SweeperTestLazySweepingDuringAllocationTest>::new_sweeper_test_lazy_sweeping_during_allocation_test())).0).release().cast())
    };
}

pub const OBJECTS_PER_PAGE: usize = (PAGE_SIZE
    - ((size_of::<NormalPage>() + ALLOCATION_GRANULARITY.wrapping_sub(1))
        & -(ALLOCATION_GRANULARITY as isize) as usize))
    / (size_of::<GCed<240>>() + size_of::<HeapObjectHeader>());

pub const TEST_BODY_CONFIG: GCConfig = GCConfig {
    collection_type: CollectionType::Major,
    stack_state: EmbedderStackState::NoHeapPointers,
    marking_type: HeapMarkingType::Atomic,
    sweeping_type: HeapSweepingType::IncrementalAndConcurrent,
    free_memory_handling: FreeMemoryHandling::RetainMemory,
    is_forced_gc: IsForcedGC::NotForced,
};

impl SweeperTestLazySweepingDuringAllocationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWEEPER_TEST_LAZY_SWEEPING_DURING_ALLOCATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SweeperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestLazySweepingDuringAllocationTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestLazySweepingDuringAllocationTest),
    pub delete: unsafe fn(*mut SweeperTestLazySweepingDuringAllocationTest),
    pub set_up: unsafe fn(*mut SweeperTestLazySweepingDuringAllocationTest),
    pub tear_down: unsafe fn(*mut SweeperTestLazySweepingDuringAllocationTest),
    pub test_body: unsafe fn(*mut SweeperTestLazySweepingDuringAllocationTest),
    pub setup: unsafe fn(*mut SweeperTestLazySweepingDuringAllocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_LAZY_SWEEPING_DURING_ALLOCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestLazySweepingDuringAllocationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SweeperTestLazySweepingDuringAllocationTestVtable {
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
pub struct SweeperTestLazySweepingNormalPagesTest {
    pub base: SweeperTest,
}

rt::derives!(SweeperTestLazySweepingNormalPagesTest, base: SweeperTest);

impl SweeperTestLazySweepingNormalPagesTest {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut 0),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            344
        );
        self.precise_gc();
        expect_eq!(
            Ptr::to(&mut 0),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            346
        );
        make_garbage_collected::<GCed<8>>(self.get_allocation_handle());
        Heap::from_mut(self.get_heap()).collect_garbage(SWEEPER_TEST_LAZY_SWEEPING_NORMAL_PAGES_TEST_TEST_BODY_CONFIG);
        expect_eq!(
            Ptr::to(&mut 0),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            356
        );
        make_garbage_collected::<GCed<8>>(self.get_allocation_handle());
        expect_eq!(
            Ptr::to(&mut 1),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            358
        );
        self.precise_gc();
        expect_eq_2!(
            Ptr::to(&mut 2),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"2u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            360
        );
    }
}

pub static SWEEPER_TEST_LAZY_SWEEPING_NORMAL_PAGES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_lazy_sweeping_normal_pages_test_test_info() {
    *SWEEPER_TEST_LAZY_SWEEPING_NORMAL_PAGES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"LazySweepingNormalPages".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 342)).0), get_type_id_sweeper_test(), SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 342), SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 342), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSweeperTestLazySweepingNormalPagesTest>(TestFactoryImpl::<SweeperTestLazySweepingNormalPagesTest>::new_sweeper_test_lazy_sweeping_normal_pages_test())).0).release().cast())
    };
}

pub const SWEEPER_TEST_LAZY_SWEEPING_NORMAL_PAGES_TEST_TEST_BODY_CONFIG: GCConfig = GCConfig {
    collection_type: CollectionType::Major,
    stack_state: EmbedderStackState::NoHeapPointers,
    marking_type: HeapMarkingType::Atomic,
    sweeping_type: HeapSweepingType::Incremental,
    free_memory_handling: FreeMemoryHandling::RetainMemory,
    is_forced_gc: IsForcedGC::NotForced,
};

impl SweeperTestLazySweepingNormalPagesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWEEPER_TEST_LAZY_SWEEPING_NORMAL_PAGES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SweeperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestLazySweepingNormalPagesTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestLazySweepingNormalPagesTest),
    pub delete: unsafe fn(*mut SweeperTestLazySweepingNormalPagesTest),
    pub set_up: unsafe fn(*mut SweeperTestLazySweepingNormalPagesTest),
    pub tear_down: unsafe fn(*mut SweeperTestLazySweepingNormalPagesTest),
    pub test_body: unsafe fn(*mut SweeperTestLazySweepingNormalPagesTest),
    pub setup: unsafe fn(*mut SweeperTestLazySweepingNormalPagesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_LAZY_SWEEPING_NORMAL_PAGES_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestLazySweepingNormalPagesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SweeperTestLazySweepingNormalPagesTestVtable {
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
pub struct AllocatingFinalizer {
    pub allocation_handle: Ptr<AllocationHandle>,
}

impl AllocatingFinalizer {
    #[inline]
    pub unsafe fn new(allocation_handle: Ptr<AllocationHandle>) -> Self { Self { allocation_handle } }

    #[inline]
    pub unsafe fn destroy(&self) {
        make_garbage_collected::<GCed<8>>(self.allocation_handle);
        *DESTRUCTOR_CALLCOUNT.p().m() = (*DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }
}

pub static DESTRUCTOR_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestAllocationDuringFinalizationIsNotSweptTest {
    pub base: SweeperTest,
}

rt::derives!(SweeperTestAllocationDuringFinalizationIsNotSweptTest, base: SweeperTest);

impl SweeperTestAllocationDuringFinalizationIsNotSweptTest {
    pub unsafe fn test_body(&self) {
        *DESTRUCTOR_CALLCOUNT.p().m() = 0;
        *G_DESTRUCTOR_CALLCOUNT.p().m() = 0;
        make_garbage_collected_4::<AllocatingFinalizer, _, _>(
            self.get_allocation_handle(),
            self.get_allocation_handle(),
        );
        self.precise_gc();
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_usize_u32(c"0u".p(), c"AllocatingFinalizer::destructor_callcount_".p(), Ptr::to(&mut 0), DESTRUCTOR_CALLCOUNT.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(),
                        387,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(
            Ptr::to(&mut 0),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            388
        );
    }
}

pub static SWEEPER_TEST_ALLOCATION_DURING_FINALIZATION_IS_NOT_SWEPT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_sweeper_test_allocation_during_finalization_is_not_swept_test_test_info() {
    *SWEEPER_TEST_ALLOCATION_DURING_FINALIZATION_IS_NOT_SWEPT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocationDuringFinalizationIsNotSwept".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 381)).0), get_type_id_sweeper_test(), SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 381), SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 381), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSweeperTestAllocationDuringFinalizationIsNotSweptTest>(TestFactoryImpl::<SweeperTestAllocationDuringFinalizationIsNotSweptTest>::new_sweeper_test_allocation_during_finalization_is_not_swept_test())).0).release().cast())
    };
}

impl SweeperTestAllocationDuringFinalizationIsNotSweptTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWEEPER_TEST_ALLOCATION_DURING_FINALIZATION_IS_NOT_SWEPT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SweeperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestAllocationDuringFinalizationIsNotSweptTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestAllocationDuringFinalizationIsNotSweptTest),
    pub delete: unsafe fn(*mut SweeperTestAllocationDuringFinalizationIsNotSweptTest),
    pub set_up: unsafe fn(*mut SweeperTestAllocationDuringFinalizationIsNotSweptTest),
    pub tear_down: unsafe fn(*mut SweeperTestAllocationDuringFinalizationIsNotSweptTest),
    pub test_body: unsafe fn(*mut SweeperTestAllocationDuringFinalizationIsNotSweptTest),
    pub setup:
        unsafe fn(*mut SweeperTestAllocationDuringFinalizationIsNotSweptTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_ALLOCATION_DURING_FINALIZATION_IS_NOT_SWEPT_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestAllocationDuringFinalizationIsNotSweptTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SweeperTestAllocationDuringFinalizationIsNotSweptTestVtable {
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
pub struct SweeperTestDiscardingNormalPageMemoryTest {
    pub base: SweeperTest,
}

rt::derives!(SweeperTestDiscardingNormalPageMemoryTest, base: SweeperTest);

impl SweeperTestDiscardingNormalPageMemoryTest {
    pub unsafe fn test_body(&self) {
        if !Sweeper::can_discard_memory() {
            return;
        }
        // Test ensures that free list payload is discarded and accounted for on page
        // level.
        let holder = make_garbage_collected::<GCed<1>>(self.get_allocation_handle());
        self.conservative_memory_discarding_gc();
        let page = BasePage::from_payload_mut(holder.cast());
        // Assume the `holder` object is the first on the page for simplifying exact
        // discarded count.
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_ptr::<GCed<1>>(c"static_cast<void*>(page->PayloadStart() + sizeof(HeapObjectHeader))".p(), c"holder".p(), Ptr::to(&mut page.payload_start_mut().add(size_of::<HeapObjectHeader>()).cast()), holder.p()));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(),
                            402,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        // No other object on the page is live.
        let free_list_payload_start = page
            .payload_start_mut()
            .add(HeapObjectHeader::from_object_mut(holder.cast()).allocated_size::<{ AccessMode::NonAtomic as u8 }>())
            .add(size_of::<usize>());
        let start = round_up_usize(
            free_list_payload_start.raw() as usize,
            self.get_platform().get_page_allocator().commit_page_size() as isize,
        );
        let end = round_down_usize(
            page.payload_end_mut().raw() as usize,
            self.get_platform().get_page_allocator().commit_page_size() as isize,
        );
        expect_gt_2!(end.p(), start.p(), c"end", c"start", c"../../test/unittests/heap/cppgc/sweeper-unittest.cc", 413);
        expect_eq_2!(
            Ptr::to(&mut page.discarded_memory()),
            Ptr::to(&mut end.wrapping_sub(start)),
            usize,
            usize,
            c"page->discarded_memory()",
            c"end - start",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            414
        );
    }
}

pub static SWEEPER_TEST_DISCARDING_NORMAL_PAGE_MEMORY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_discarding_normal_page_memory_test_test_info() {
    *SWEEPER_TEST_DISCARDING_NORMAL_PAGE_MEMORY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"DiscardingNormalPageMemory".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 391)).0), get_type_id_sweeper_test(), SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 391), SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 391), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSweeperTestDiscardingNormalPageMemoryTest>(TestFactoryImpl::<SweeperTestDiscardingNormalPageMemoryTest>::new_sweeper_test_discarding_normal_page_memory_test())).0).release().cast())
    };
}

impl SweeperTestDiscardingNormalPageMemoryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWEEPER_TEST_DISCARDING_NORMAL_PAGE_MEMORY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SweeperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestDiscardingNormalPageMemoryTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestDiscardingNormalPageMemoryTest),
    pub delete: unsafe fn(*mut SweeperTestDiscardingNormalPageMemoryTest),
    pub set_up: unsafe fn(*mut SweeperTestDiscardingNormalPageMemoryTest),
    pub tear_down: unsafe fn(*mut SweeperTestDiscardingNormalPageMemoryTest),
    pub test_body: unsafe fn(*mut SweeperTestDiscardingNormalPageMemoryTest),
    pub setup: unsafe fn(*mut SweeperTestDiscardingNormalPageMemoryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_DISCARDING_NORMAL_PAGE_MEMORY_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestDiscardingNormalPageMemoryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SweeperTestDiscardingNormalPageMemoryTestVtable {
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
pub struct Holder {
    pub ref_: BasicCrossThreadPersistent<GCed<1>, StrongCrossThreadPersistentPolicy>,
    pub weak_ref: BasicCrossThreadPersistent<GCed<1>, WeakCrossThreadPersistentPolicy>,
}

impl Holder {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            ref_: BasicCrossThreadPersistent::new(SourceLocation::current(source_location {
                __ptr: SOURCE_LOCATION_IMPL_347_VALUE.p(),
            })),
            weak_ref: BasicCrossThreadPersistent::new(SourceLocation::current(source_location {
                __ptr: SOURCE_LOCATION_IMPL_347_VALUE.p(),
            })),
        }
    }
}

rt::forward!(Holder as New: new() -> Self = Self::new);

impl Holder {
    #[inline]
    pub unsafe fn destroy(&self) {
        expect_false_6!(self.ref_.p(), c"../../test/unittests/heap/cppgc/sweeper-unittest.cc", c"ref", 427);
        expect_false_6!(self.weak_ref.p(), c"../../test/unittests/heap/cppgc/sweeper-unittest.cc", c"weak_ref", 428);
        *HOLDER_DESTRUCTOR_CALLCOUNT.p().m() = (*HOLDER_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
        self.weak_ref.destroy();
        self.ref_.destroy();
    }
}

pub static HOLDER_DESTRUCTOR_CALLCOUNT: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest {
    pub base: SweeperTest,
}

rt::derives!(SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest, base: SweeperTest);

impl SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest {
    pub unsafe fn test_body(&self) {
        *HOLDER_DESTRUCTOR_CALLCOUNT.p().m() = 0;
        let holder = make_garbage_collected::<Holder>(self.get_allocation_handle());
        rt::scoped!(unique_ptr<heap::Heap, default_delete<heap::Heap>>, remote_heap = {
            rt::scoped!(shared_ptr<TestPlatform>, t = self.get_platform_handle());
            let a = <shared_ptr<Platform>>::from_shared_ptr(t.p());
            rt::object!(t_2 = HeapOptions::default());
            heap::Heap::create(a, t_2)
        });
        // The case below must be able to clear both, the CTP and WCTP.
        holder.ref_.assign_ptr(make_garbage_collected::<GCed<1>>(remote_heap.get_allocation_handle()));
        holder.weak_ref.assign_ptr(make_garbage_collected::<GCed<1>>(remote_heap.get_allocation_handle()));
        rt::object!(
            no_concurrent_sweep_scope =
                DisableBackgroundTasksScope::construct(rt::scoped(self.get_platform_handle()).0.get())
        );
        Heap::from_mut(self.get_heap()).collect_garbage(GCConfig {
            collection_type: CollectionType::Major,
            stack_state: EmbedderStackState::NoHeapPointers,
            marking_type: HeapMarkingType::Atomic,
            sweeping_type: HeapSweepingType::IncrementalAndConcurrent,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
            is_forced_gc: IsForcedGC::NotForced,
        });
        // `holder` is unreachable (as the stack is not scanned) and will be
        // reclaimed. Its payload memory is generally poisoned at this point. The
        // CrossThreadPersistent slot should be unpoisoned.

        // Terminate the remote heap which should also clear `holder->ref`. The slot
        // for `ref` should have been unpoisoned by the GC.
        Heap::from_mut(remote_heap.get()).terminate();
        // Finish the sweeper which will find the CrossThreadPersistent in cleared
        // state.
        Heap::from_mut(self.get_heap()).sweeper_mut().finish_if_running();
        expect_eq_2!(
            Ptr::to(&mut 1),
            HOLDER_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"Holder::destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            469
        );
    }
}

pub static SWEEPER_TEST_CROSS_THREAD_PERSISTENT_CAN_BE_CLEARED_FROM_OTHER_THREAD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_cross_thread_persistent_can_be_cleared_from_other_thread_test_test_info() {
    *SWEEPER_TEST_CROSS_THREAD_PERSISTENT_CAN_BE_CLEARED_FROM_OTHER_THREAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"CrossThreadPersistentCanBeClearedFromOtherThread".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 441)).0), get_type_id_sweeper_test(), SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 441), SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 441), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest>(TestFactoryImpl::<SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest>::new_sweeper_test_cross_thread_persistent_can_be_cleared_from_other_thread_test())).0).release().cast())
    };
}

impl SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWEEPER_TEST_CROSS_THREAD_PERSISTENT_CAN_BE_CLEARED_FROM_OTHER_THREAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SweeperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest),
    pub delete: unsafe fn(*mut SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest),
    pub set_up: unsafe fn(*mut SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest),
    pub tear_down: unsafe fn(*mut SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest),
    pub test_body: unsafe fn(*mut SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest),
    pub setup: unsafe fn(
        *mut SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_CROSS_THREAD_PERSISTENT_CAN_BE_CLEARED_FROM_OTHER_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTestVtable {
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
pub struct SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest {
    pub base: SweeperTest,
}

rt::derives!(SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest, base: SweeperTest);

impl SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest {
    pub unsafe fn test_body(&self) {
        *HOLDER_DESTRUCTOR_CALLCOUNT.p().m() = 0;
        let holder = make_garbage_collected::<Holder>(self.get_allocation_handle());
        rt::scoped!(unique_ptr<heap::Heap, default_delete<heap::Heap>>, remote_heap = {
            rt::scoped!(shared_ptr<TestPlatform>, t = self.get_platform_handle());
            let a = <shared_ptr<Platform>>::from_shared_ptr(t.p());
            rt::object!(t_2 = HeapOptions::default());
            heap::Heap::create(a, t_2)
        });
        holder.weak_ref.assign_ptr(make_garbage_collected::<GCed<1>>(remote_heap.get_allocation_handle()));
        rt::object!(
            no_concurrent_sweep_scope =
                DisableBackgroundTasksScope::construct(rt::scoped(self.get_platform_handle()).0.get())
        );
        Heap::from_mut(self.get_heap()).collect_garbage(
            SWEEPER_TEST_WEAK_CROSS_THREAD_PERSISTENT_CAN_BE_CLEARED_FROM_OTHER_THREAD_TEST_TEST_BODY_CONFIG,
        );
        // `holder` is unreachable (as the stack is not scanned) and will be
        // reclaimed. Its payload memory is generally poisoned at this point. The
        // WeakCrossThreadPersistent slot should be unpoisoned during clearing.

        // GC in the remote heap should also clear `holder->weak_ref`. The slot for
        // `weak_ref` should be unpoisoned by the GC.
        Heap::from_mut(remote_heap.get()).collect_garbage(GCConfig {
            collection_type: CollectionType::Major,
            stack_state: EmbedderStackState::NoHeapPointers,
            marking_type: HeapMarkingType::Atomic,
            sweeping_type: HeapSweepingType::Atomic,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
            is_forced_gc: IsForcedGC::NotForced,
        });
        // Finish the sweeper which will find the CrossThreadPersistent in cleared
        // state.
        Heap::from_mut(self.get_heap()).sweeper_mut().finish_if_running();
        expect_eq_2!(
            Ptr::to(&mut 1),
            HOLDER_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"Holder::destructor_callcount",
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            501
        );
    }
}

pub static SWEEPER_TEST_WEAK_CROSS_THREAD_PERSISTENT_CAN_BE_CLEARED_FROM_OTHER_THREAD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_weak_cross_thread_persistent_can_be_cleared_from_other_thread_test_test_info() {
    *SWEEPER_TEST_WEAK_CROSS_THREAD_PERSISTENT_CAN_BE_CLEARED_FROM_OTHER_THREAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakCrossThreadPersistentCanBeClearedFromOtherThread".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 472)).0), get_type_id_sweeper_test(), SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 472), SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 472), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest>(TestFactoryImpl::<SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest>::new_sweeper_test_weak_cross_thread_persistent_can_be_cleared_from_other_thread_test())).0).release().cast())
    };
}

pub const SWEEPER_TEST_WEAK_CROSS_THREAD_PERSISTENT_CAN_BE_CLEARED_FROM_OTHER_THREAD_TEST_TEST_BODY_CONFIG: GCConfig =
    GCConfig {
        collection_type: CollectionType::Major,
        stack_state: EmbedderStackState::NoHeapPointers,
        marking_type: HeapMarkingType::Atomic,
        sweeping_type: HeapSweepingType::IncrementalAndConcurrent,
        free_memory_handling: FreeMemoryHandling::RetainMemory,
        is_forced_gc: IsForcedGC::NotForced,
    };

impl SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SWEEPER_TEST_WEAK_CROSS_THREAD_PERSISTENT_CAN_BE_CLEARED_FROM_OTHER_THREAD_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SweeperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest),
    pub delete: unsafe fn(*mut SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest),
    pub set_up: unsafe fn(*mut SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest),
    pub tear_down: unsafe fn(*mut SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest),
    pub test_body: unsafe fn(*mut SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest),
    pub setup: unsafe fn(
        *mut SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_WEAK_CROSS_THREAD_PERSISTENT_CAN_BE_CLEARED_FROM_OTHER_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTestVtable {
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
pub struct SweeperTestSweepOnAllocationTakeLastFreeListEntryTest {
    pub base: SweeperTest,
}

rt::derives!(SweeperTestSweepOnAllocationTakeLastFreeListEntryTest, base: SweeperTest);

impl SweeperTestSweepOnAllocationTakeLastFreeListEntryTest {
    pub unsafe fn test_body(&self) {
        // The test allocates the following layout:
        // |--object-A--|-object-B-|--object-A--|---free-space---|
        // Objects A are reachable, whereas object B is not. sizeof(B) is smaller than
        // that of A. The test starts garbage-collection with lazy sweeping, then
        // tries to allocate object A, expecting the allocation to end up on the same
        // page at the free-space.
        self.precise_gc();
        // Allocate the layout.
        rt::object!(
            a1 = BasicPersistent::<GCed<256>, StrongPersistentPolicy>::construct_256(
                make_garbage_collected::<GCed<256>>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_116_VALUE.p() })
            )
        );
        make_garbage_collected::<GCed<240>>(self.get_allocation_handle());
        rt::object!(
            a2 = BasicPersistent::<GCed<256>, StrongPersistentPolicy>::construct_256(
                make_garbage_collected::<GCed<256>>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_606_VALUE.p() })
            )
        );
        let free_space_start: Ptr<u8> = {
            let t = rt::room!(ObjectView<{ AccessMode::NonAtomic as u8 }>);
            t.construct(HeapObjectHeader::from_object_mut(a2.get().cast()));
            t.end()
        };
        // Start the GC without sweeping.
        rt::object!(
            no_concurrent_sweep_scope =
                DisableBackgroundTasksScope::construct(rt::scoped(self.get_platform_handle()).0.get())
        );
        Heap::from_mut(self.get_heap())
            .collect_garbage(SWEEPER_TEST_SWEEP_ON_ALLOCATION_TAKE_LAST_FREE_LIST_ENTRY_TEST_TEST_BODY_CONFIG);
        // Allocate and sweep.
        let allocated_after_sweeping = make_garbage_collected::<GCed<256>>(self.get_allocation_handle());
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_str_str(c"free_space_start".p(), c"reinterpret_cast<ConstAddress>( &HeapObjectHeader::FromObject(allocated_after_sweeping))".p(), free_space_start.p(), Ptr::to(&mut HeapObjectHeader::from_object(allocated_after_sweeping.cast()).cast())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(),
                    537,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SWEEPER_TEST_SWEEP_ON_ALLOCATION_TAKE_LAST_FREE_LIST_ENTRY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_sweeper_test_sweep_on_allocation_take_last_free_list_entry_test_test_info() {
    *SWEEPER_TEST_SWEEP_ON_ALLOCATION_TAKE_LAST_FREE_LIST_ENTRY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"SweepOnAllocationTakeLastFreeListEntry".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 504)).0), get_type_id_sweeper_test(), SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 504), SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".p(), 504), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSweeperTestSweepOnAllocationTakeLastFreeListEntryTest>(TestFactoryImpl::<SweeperTestSweepOnAllocationTakeLastFreeListEntryTest>::new_sweeper_test_sweep_on_allocation_take_last_free_list_entry_test())).0).release().cast())
    };
}

pub const SWEEPER_TEST_SWEEP_ON_ALLOCATION_TAKE_LAST_FREE_LIST_ENTRY_TEST_TEST_BODY_CONFIG: GCConfig = GCConfig {
    collection_type: CollectionType::Major,
    stack_state: EmbedderStackState::NoHeapPointers,
    marking_type: HeapMarkingType::Atomic,
    sweeping_type: HeapSweepingType::IncrementalAndConcurrent,
    free_memory_handling: FreeMemoryHandling::RetainMemory,
    is_forced_gc: IsForcedGC::NotForced,
};

impl SweeperTestSweepOnAllocationTakeLastFreeListEntryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SweeperTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWEEPER_TEST_SWEEP_ON_ALLOCATION_TAKE_LAST_FREE_LIST_ENTRY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SweeperTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepOnAllocationTakeLastFreeListEntryTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestSweepOnAllocationTakeLastFreeListEntryTest),
    pub delete: unsafe fn(*mut SweeperTestSweepOnAllocationTakeLastFreeListEntryTest),
    pub set_up: unsafe fn(*mut SweeperTestSweepOnAllocationTakeLastFreeListEntryTest),
    pub tear_down: unsafe fn(*mut SweeperTestSweepOnAllocationTakeLastFreeListEntryTest),
    pub test_body: unsafe fn(*mut SweeperTestSweepOnAllocationTakeLastFreeListEntryTest),
    pub setup:
        unsafe fn(*mut SweeperTestSweepOnAllocationTakeLastFreeListEntryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_SWEEP_ON_ALLOCATION_TAKE_LAST_FREE_LIST_ENTRY_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestSweepOnAllocationTakeLastFreeListEntryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SweeperTestSweepOnAllocationTakeLastFreeListEntryTestVtable {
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
