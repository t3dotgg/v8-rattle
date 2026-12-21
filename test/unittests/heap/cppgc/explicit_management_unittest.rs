// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/explicit-management-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::{
    AdditionalBytes, make_garbage_collected, make_garbage_collected_with_additional_bytes,
};
use crate::include::cppgc::explicit_management::{free_unreferenced_object, resize};
use crate::lib::memory::{
    UniquePtrExplicitManagementTestFreeBailsOutDuringGCTest, UniquePtrExplicitManagementTestFreeLargeObjectTest,
    UniquePtrExplicitManagementTestFreeRegularObjectToFreeListTest,
    UniquePtrExplicitManagementTestFreeRegularObjectToLABTest, UniquePtrExplicitManagementTestGrowAtLABTest,
    UniquePtrExplicitManagementTestGrowPastLargeObjectThresholdTest,
    UniquePtrExplicitManagementTestGrowShrinkAtLABTest, UniquePtrExplicitManagementTestResizeBailsOutDuringGCTest,
    UniquePtrExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest,
    UniquePtrExplicitManagementTestShrinkFreeListTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::macros::round_up;
use crate::src::heap::cppgc_internal::free_list::FreeListBlock;
use crate::src::heap::cppgc_internal::globals::{AccessMode, LARGE_OBJECT_SIZE_THRESHOLD};
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage};
use crate::src::heap::cppgc_internal::heap_space::NormalPageSpace;
use crate::src::heap::cppgc_internal::object_allocator::ObjectAllocator;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_explicit_management_test;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq_4, assert_true, expect_eq,
    expect_eq_2, expect_false, expect_false_2, expect_false_4, expect_true, expect_true_2, expect_true_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest {
    pub base: TestWithHeap,
}

rt::derives!(ExplicitManagementTest, base: TestWithHeap);

impl ExplicitManagementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EXPLICIT_MANAGEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }

    #[inline]
    pub unsafe fn allocated_object_size(&self) -> usize {
        let heap = Heap::from_mut(self.get_heap());
        heap.stats_collector().notify_safe_point_for_testing();
        heap.stats_collector().allocated_object_size()
    }

    #[inline]
    pub unsafe fn reset_linear_allocation_buffers(&self) {
        Heap::from_mut(self.get_heap()).object_allocator().reset_linear_allocation_buffers();
    }

    #[inline]
    pub unsafe fn tear_down(&self) {
        self.precise_gc();
        Test::tear_down(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestVtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTest),
    pub delete: unsafe fn(*mut ExplicitManagementTest),
    pub set_up: unsafe fn(*mut ExplicitManagementTest),
    pub tear_down: unsafe fn(*mut ExplicitManagementTest),
    pub test_body: unsafe fn(*mut ExplicitManagementTest),
    pub setup: unsafe fn(*mut ExplicitManagementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EXPLICIT_MANAGEMENT_TEST_VTABLE: rt::Const<(rt::VTable<ExplicitManagementTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ExplicitManagementTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DynamicallySized {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestFreeRegularObjectToLABTest {
    pub base: ExplicitManagementTest,
}

rt::derives!(ExplicitManagementTestFreeRegularObjectToLABTest, base: ExplicitManagementTest);

impl ExplicitManagementTestFreeRegularObjectToLABTest {
    pub unsafe fn test_body(&self) {
        let o = make_garbage_collected::<DynamicallySized>(self.get_heap().get_allocation_handle());
        let space = NormalPageSpace::from_mut(BasePage::from_payload_mut(o.cast()).space());
        let lab = space.linear_allocation_buffer();
        let header = HeapObjectHeader::from_object_mut(o.cast());
        let size = header.allocated_size::<{ AccessMode::NonAtomic as u8 }>();
        let needle = header.cast::<u8>();
        // Test checks freeing to LAB.
        assert_eq_4!(
            Ptr::to(&mut lab.start()),
            Ptr::to(&mut header.object_end()),
            c"lab.start()",
            c"header.ObjectEnd()",
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            58
        );
        let lab_size_before_free = lab.size();
        let allocated_size_before = self.allocated_object_size();
        free_unreferenced_object(self.get_heap_handle(), o);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_u8(c"lab.start()".p(), c"reinterpret_cast<Address>(needle)".p(), Ptr::to(&mut lab.start()), Ptr::to(&mut { needle })));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(),
                        62,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut lab_size_before_free.wrapping_add(size)),
            Ptr::to(&mut lab.size()),
            usize,
            usize,
            c"lab_size_before_free + size",
            c"lab.size()",
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            63
        );
        // LAB is included in allocated object size, so no change is expected.
        expect_eq!(
            allocated_size_before.p(),
            Ptr::to(&mut self.allocated_object_size()),
            usize,
            usize,
            c"allocated_size_before",
            c"AllocatedObjectSize()",
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            65
        );
        expect_false_2!(
            space.free_list().contains_for_testing(FreeListBlock { address: needle.cast(), size }),
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            c"space.free_list().ContainsForTesting({needle, size})",
            66
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ExplicitManagementTest".p(), rt::zeroed!(allocator<i8>))).0), c"FreeRegularObjectToLAB".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 49)).0), get_type_id_explicit_management_test(), SuiteApiResolver::<ExplicitManagementTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), 49), SuiteApiResolver::<ExplicitManagementTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), 49), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrExplicitManagementTestFreeRegularObjectToLABTest>(TestFactoryImpl::<ExplicitManagementTestFreeRegularObjectToLABTest>::new_explicit_management_test_free_regular_object_to_lab_test())).0).release().cast())
    };
}

impl ExplicitManagementTestFreeRegularObjectToLABTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ExplicitManagementTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EXPLICIT_MANAGEMENT_TEST_FREE_REGULAR_OBJECT_TO_LAB_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ExplicitManagementTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestFreeRegularObjectToLABTestVtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTestFreeRegularObjectToLABTest),
    pub delete: unsafe fn(*mut ExplicitManagementTestFreeRegularObjectToLABTest),
    pub set_up: unsafe fn(*mut ExplicitManagementTestFreeRegularObjectToLABTest),
    pub tear_down: unsafe fn(*mut ExplicitManagementTestFreeRegularObjectToLABTest),
    pub test_body: unsafe fn(*mut ExplicitManagementTestFreeRegularObjectToLABTest),
    pub setup: unsafe fn(*mut ExplicitManagementTestFreeRegularObjectToLABTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EXPLICIT_MANAGEMENT_TEST_FREE_REGULAR_OBJECT_TO_LAB_TEST_VTABLE: rt::Const<(
    rt::VTable<ExplicitManagementTestFreeRegularObjectToLABTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ExplicitManagementTestFreeRegularObjectToLABTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ExplicitManagementTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestFreeRegularObjectToFreeListTest {
    pub base: ExplicitManagementTest,
}

rt::derives!(ExplicitManagementTestFreeRegularObjectToFreeListTest, base: ExplicitManagementTest);

impl ExplicitManagementTestFreeRegularObjectToFreeListTest {
    pub unsafe fn test_body(&self) {
        let o = make_garbage_collected::<DynamicallySized>(self.get_heap().get_allocation_handle());
        let space = NormalPageSpace::from_mut(BasePage::from_payload_mut(o.cast()).space());
        let lab = space.linear_allocation_buffer();
        let header = HeapObjectHeader::from_object_mut(o.cast());
        let size = header.allocated_size::<{ AccessMode::NonAtomic as u8 }>();
        let needle = header.cast::<u8>();
        // Test checks freeing to free list.
        self.reset_linear_allocation_buffers();
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_ptrrtcvoid(c"lab.start()".p(), c"nullptr".p(), Ptr::to(&mut lab.start()), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(),
                            79,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        let allocated_size_before = self.allocated_object_size();
        free_unreferenced_object(self.get_heap_handle(), o);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_ptrrtcvoid(c"lab.start()".p(), c"nullptr".p(), Ptr::to(&mut lab.start()), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(),
                        82,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut allocated_size_before.wrapping_sub(size)),
            Ptr::to(&mut self.allocated_object_size()),
            usize,
            usize,
            c"allocated_size_before - size",
            c"AllocatedObjectSize()",
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            83
        );
        expect_true_2!(
            space.free_list().contains_for_testing(FreeListBlock { address: needle.cast(), size }),
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            c"space.free_list().ContainsForTesting({needle, size})",
            84
        );
    }
}

pub static EXPLICIT_MANAGEMENT_TEST_FREE_REGULAR_OBJECT_TO_FREE_LIST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_explicit_management_test_free_regular_object_to_free_list_test_test_info() {
    *EXPLICIT_MANAGEMENT_TEST_FREE_REGULAR_OBJECT_TO_FREE_LIST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ExplicitManagementTest".p(), rt::zeroed!(allocator<i8>))).0), c"FreeRegularObjectToFreeList".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 69)).0), get_type_id_explicit_management_test(), SuiteApiResolver::<ExplicitManagementTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), 69), SuiteApiResolver::<ExplicitManagementTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), 69), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrExplicitManagementTestFreeRegularObjectToFreeListTest>(TestFactoryImpl::<ExplicitManagementTestFreeRegularObjectToFreeListTest>::new_explicit_management_test_free_regular_object_to_free_list_test())).0).release().cast())
    };
}

impl ExplicitManagementTestFreeRegularObjectToFreeListTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ExplicitManagementTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EXPLICIT_MANAGEMENT_TEST_FREE_REGULAR_OBJECT_TO_FREE_LIST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ExplicitManagementTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestFreeRegularObjectToFreeListTestVtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTestFreeRegularObjectToFreeListTest),
    pub delete: unsafe fn(*mut ExplicitManagementTestFreeRegularObjectToFreeListTest),
    pub set_up: unsafe fn(*mut ExplicitManagementTestFreeRegularObjectToFreeListTest),
    pub tear_down: unsafe fn(*mut ExplicitManagementTestFreeRegularObjectToFreeListTest),
    pub test_body: unsafe fn(*mut ExplicitManagementTestFreeRegularObjectToFreeListTest),
    pub setup:
        unsafe fn(*mut ExplicitManagementTestFreeRegularObjectToFreeListTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EXPLICIT_MANAGEMENT_TEST_FREE_REGULAR_OBJECT_TO_FREE_LIST_TEST_VTABLE: rt::Const<(
    rt::VTable<ExplicitManagementTestFreeRegularObjectToFreeListTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ExplicitManagementTestFreeRegularObjectToFreeListTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ExplicitManagementTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestFreeLargeObjectTest {
    pub base: ExplicitManagementTest,
}

rt::derives!(ExplicitManagementTestFreeLargeObjectTest, base: ExplicitManagementTest);

impl ExplicitManagementTestFreeLargeObjectTest {
    pub unsafe fn test_body(&self) {
        let o = make_garbage_collected_with_additional_bytes::<DynamicallySized>(
            self.get_heap().get_allocation_handle(),
            AdditionalBytes::new(LARGE_OBJECT_SIZE_THRESHOLD as u32),
        );
        let page = BasePage::from_payload_mut(o.cast());
        let heap = page.heap();
        assert_true!(
            page.is_large(),
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            c"page->is_large()",
            93
        );
        let needle = o.cast::<u8>();
        let size = LargePage::from(page).payload_size();
        expect_true_3!(
            heap.page_backend_mut().lookup(needle),
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            c"heap.page_backend()->Lookup(needle)",
            96
        );
        let allocated_size_before = self.allocated_object_size();
        free_unreferenced_object(self.get_heap_handle(), o);
        expect_false_4!(
            heap.page_backend_mut().lookup(needle),
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            c"heap.page_backend()->Lookup(needle)",
            99
        );
        expect_eq_2!(
            Ptr::to(&mut allocated_size_before.wrapping_sub(size)),
            Ptr::to(&mut self.allocated_object_size()),
            usize,
            usize,
            c"allocated_size_before - size",
            c"AllocatedObjectSize()",
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            100
        );
    }
}

pub static EXPLICIT_MANAGEMENT_TEST_FREE_LARGE_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_explicit_management_test_free_large_object_test_test_info() {
    *EXPLICIT_MANAGEMENT_TEST_FREE_LARGE_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ExplicitManagementTest".p(), rt::zeroed!(allocator<i8>))).0), c"FreeLargeObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 87)).0), get_type_id_explicit_management_test(), SuiteApiResolver::<ExplicitManagementTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), 87), SuiteApiResolver::<ExplicitManagementTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), 87), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrExplicitManagementTestFreeLargeObjectTest>(TestFactoryImpl::<ExplicitManagementTestFreeLargeObjectTest>::new_explicit_management_test_free_large_object_test())).0).release().cast())
    };
}

impl ExplicitManagementTestFreeLargeObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ExplicitManagementTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EXPLICIT_MANAGEMENT_TEST_FREE_LARGE_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ExplicitManagementTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestFreeLargeObjectTestVtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTestFreeLargeObjectTest),
    pub delete: unsafe fn(*mut ExplicitManagementTestFreeLargeObjectTest),
    pub set_up: unsafe fn(*mut ExplicitManagementTestFreeLargeObjectTest),
    pub tear_down: unsafe fn(*mut ExplicitManagementTestFreeLargeObjectTest),
    pub test_body: unsafe fn(*mut ExplicitManagementTestFreeLargeObjectTest),
    pub setup: unsafe fn(*mut ExplicitManagementTestFreeLargeObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EXPLICIT_MANAGEMENT_TEST_FREE_LARGE_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<ExplicitManagementTestFreeLargeObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ExplicitManagementTestFreeLargeObjectTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ExplicitManagementTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestFreeBailsOutDuringGCTest {
    pub base: ExplicitManagementTest,
}

rt::derives!(ExplicitManagementTestFreeBailsOutDuringGCTest, base: ExplicitManagementTest);

impl ExplicitManagementTestFreeBailsOutDuringGCTest {
    pub unsafe fn test_body(&self) {
        let snapshot_before = self.allocated_object_size();
        let o = make_garbage_collected::<DynamicallySized>(self.get_heap().get_allocation_handle());
        let heap = BasePage::from_payload_mut(o.cast()).heap();
        heap.set_in_atomic_pause_for_testing(true);
        let allocated_size_before = self.allocated_object_size();
        free_unreferenced_object(self.get_heap_handle(), o);
        expect_eq!(
            allocated_size_before.p(),
            Ptr::to(&mut self.allocated_object_size()),
            usize,
            usize,
            c"allocated_size_before",
            c"AllocatedObjectSize()",
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            111
        );
        heap.set_in_atomic_pause_for_testing(false);
        self.reset_linear_allocation_buffers();
        free_unreferenced_object(self.get_heap_handle(), o);
        expect_eq_2!(
            snapshot_before.p(),
            Ptr::to(&mut self.allocated_object_size()),
            usize,
            usize,
            c"snapshot_before",
            c"AllocatedObjectSize()",
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            115
        );
    }
}

pub static EXPLICIT_MANAGEMENT_TEST_FREE_BAILS_OUT_DURING_GC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_explicit_management_test_free_bails_out_during_gc_test_test_info() {
    *EXPLICIT_MANAGEMENT_TEST_FREE_BAILS_OUT_DURING_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ExplicitManagementTest".p(), rt::zeroed!(allocator<i8>))).0), c"FreeBailsOutDuringGC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 103)).0), get_type_id_explicit_management_test(), SuiteApiResolver::<ExplicitManagementTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), 103), SuiteApiResolver::<ExplicitManagementTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), 103), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrExplicitManagementTestFreeBailsOutDuringGCTest>(TestFactoryImpl::<ExplicitManagementTestFreeBailsOutDuringGCTest>::new_explicit_management_test_free_bails_out_during_gc_test())).0).release().cast())
    };
}

impl ExplicitManagementTestFreeBailsOutDuringGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ExplicitManagementTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EXPLICIT_MANAGEMENT_TEST_FREE_BAILS_OUT_DURING_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ExplicitManagementTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestFreeBailsOutDuringGCTestVtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTestFreeBailsOutDuringGCTest),
    pub delete: unsafe fn(*mut ExplicitManagementTestFreeBailsOutDuringGCTest),
    pub set_up: unsafe fn(*mut ExplicitManagementTestFreeBailsOutDuringGCTest),
    pub tear_down: unsafe fn(*mut ExplicitManagementTestFreeBailsOutDuringGCTest),
    pub test_body: unsafe fn(*mut ExplicitManagementTestFreeBailsOutDuringGCTest),
    pub setup: unsafe fn(*mut ExplicitManagementTestFreeBailsOutDuringGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EXPLICIT_MANAGEMENT_TEST_FREE_BAILS_OUT_DURING_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<ExplicitManagementTestFreeBailsOutDuringGCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ExplicitManagementTestFreeBailsOutDuringGCTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ExplicitManagementTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestGrowAtLABTest {
    pub base: ExplicitManagementTest,
}

rt::derives!(ExplicitManagementTestGrowAtLABTest, base: ExplicitManagementTest);

impl ExplicitManagementTestGrowAtLABTest {
    pub unsafe fn test_body(&self) {
        let o = make_garbage_collected::<DynamicallySized>(self.get_heap().get_allocation_handle());
        let header = HeapObjectHeader::from_object_mut(o.cast());
        assert_true!(
            !header.is_large_object::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            c"!header.IsLargeObject()",
            122
        );
        let first_delta: usize = 8;
        expect_true!(
            resize(o, AdditionalBytes::new(first_delta as u32)),
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            c"subtle::Resize(*o, AdditionalBytes(kFirstDelta))",
            125
        );
        expect_eq!(
            Ptr::to(&mut round_up::<8>(size_of::<DynamicallySized>() + 8)),
            Ptr::to(&mut header.object_size::<{ AccessMode::NonAtomic as u8 }>()),
            usize,
            usize,
            c"RoundUp<kAllocationGranularity>(size_of_o + kFirstDelta)",
            c"header.ObjectSize()",
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            127
        );
        let second_delta: usize = 9;
        expect_true!(
            resize(o, AdditionalBytes::new(second_delta as u32)),
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            c"subtle::Resize(*o, AdditionalBytes(kSecondDelta))",
            129
        );
        expect_eq!(
            Ptr::to(&mut round_up::<8>(size_of::<DynamicallySized>() + 9)),
            Ptr::to(&mut header.object_size::<{ AccessMode::NonAtomic as u8 }>()),
            usize,
            usize,
            c"RoundUp<kAllocationGranularity>(size_of_o + kSecondDelta)",
            c"header.ObjectSize()",
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            131
        );
        // Second round didn't actually grow object because alignment restrictions
        // already forced it to be large enough on the first Grow().
        expect_eq!(
            Ptr::to(&mut round_up::<8>(size_of::<DynamicallySized>() + 8)),
            Ptr::to(&mut round_up::<8>(size_of::<DynamicallySized>() + 9)),
            usize,
            usize,
            c"RoundUp<kAllocationGranularity>(size_of_o + kFirstDelta)",
            c"RoundUp<kAllocationGranularity>(size_of_o + kSecondDelta)",
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            135
        );
        let third_delta: usize = 16;
        expect_true!(
            resize(o, AdditionalBytes::new(third_delta as u32)),
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            c"subtle::Resize(*o, AdditionalBytes(kThirdDelta))",
            137
        );
        expect_eq_2!(
            Ptr::to(&mut round_up::<8>(size_of::<DynamicallySized>() + 16)),
            Ptr::to(&mut header.object_size::<{ AccessMode::NonAtomic as u8 }>()),
            usize,
            usize,
            c"RoundUp<kAllocationGranularity>(size_of_o + kThirdDelta)",
            c"header.ObjectSize()",
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            139
        );
    }
}

pub static EXPLICIT_MANAGEMENT_TEST_GROW_AT_LAB_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_explicit_management_test_grow_at_lab_test_test_info() {
    *EXPLICIT_MANAGEMENT_TEST_GROW_AT_LAB_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ExplicitManagementTest".p(), rt::zeroed!(allocator<i8>))).0), c"GrowAtLAB".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 118)).0), get_type_id_explicit_management_test(), SuiteApiResolver::<ExplicitManagementTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), 118), SuiteApiResolver::<ExplicitManagementTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), 118), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrExplicitManagementTestGrowAtLABTest>(TestFactoryImpl::<ExplicitManagementTestGrowAtLABTest>::new_explicit_management_test_grow_at_lab_test())).0).release().cast())
    };
}

impl ExplicitManagementTestGrowAtLABTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ExplicitManagementTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EXPLICIT_MANAGEMENT_TEST_GROW_AT_LAB_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ExplicitManagementTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestGrowAtLABTestVtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTestGrowAtLABTest),
    pub delete: unsafe fn(*mut ExplicitManagementTestGrowAtLABTest),
    pub set_up: unsafe fn(*mut ExplicitManagementTestGrowAtLABTest),
    pub tear_down: unsafe fn(*mut ExplicitManagementTestGrowAtLABTest),
    pub test_body: unsafe fn(*mut ExplicitManagementTestGrowAtLABTest),
    pub setup: unsafe fn(*mut ExplicitManagementTestGrowAtLABTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EXPLICIT_MANAGEMENT_TEST_GROW_AT_LAB_TEST_VTABLE: rt::Const<(
    rt::VTable<ExplicitManagementTestGrowAtLABTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ExplicitManagementTestGrowAtLABTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ExplicitManagementTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestGrowPastLargeObjectThresholdTest {
    pub base: ExplicitManagementTest,
}

rt::derives!(ExplicitManagementTestGrowPastLargeObjectThresholdTest, base: ExplicitManagementTest);

impl ExplicitManagementTestGrowPastLargeObjectThresholdTest {
    pub unsafe fn test_body(&self) {
        let o = make_garbage_collected::<DynamicallySized>(self.get_heap().get_allocation_handle());
        let header = HeapObjectHeader::from_object_mut(o.cast());
        assert_true!(
            !header.is_large_object::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            c"!header.IsLargeObject()",
            146
        );
        expect_false_2!(
            resize(o, AdditionalBytes::new(LARGE_OBJECT_SIZE_THRESHOLD as u32)),
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            c"subtle::Resize(*o, AdditionalBytes(kLargeObjectSizeThreshold))",
            147
        );
    }
}

pub static EXPLICIT_MANAGEMENT_TEST_GROW_PAST_LARGE_OBJECT_THRESHOLD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_explicit_management_test_grow_past_large_object_threshold_test_test_info() {
    *EXPLICIT_MANAGEMENT_TEST_GROW_PAST_LARGE_OBJECT_THRESHOLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ExplicitManagementTest".p(), rt::zeroed!(allocator<i8>))).0), c"GrowPastLargeObjectThreshold".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 142)).0), get_type_id_explicit_management_test(), SuiteApiResolver::<ExplicitManagementTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), 142), SuiteApiResolver::<ExplicitManagementTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), 142), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrExplicitManagementTestGrowPastLargeObjectThresholdTest>(TestFactoryImpl::<ExplicitManagementTestGrowPastLargeObjectThresholdTest>::new_explicit_management_test_grow_past_large_object_threshold_test())).0).release().cast())
    };
}

impl ExplicitManagementTestGrowPastLargeObjectThresholdTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ExplicitManagementTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EXPLICIT_MANAGEMENT_TEST_GROW_PAST_LARGE_OBJECT_THRESHOLD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ExplicitManagementTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestGrowPastLargeObjectThresholdTestVtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTestGrowPastLargeObjectThresholdTest),
    pub delete: unsafe fn(*mut ExplicitManagementTestGrowPastLargeObjectThresholdTest),
    pub set_up: unsafe fn(*mut ExplicitManagementTestGrowPastLargeObjectThresholdTest),
    pub tear_down: unsafe fn(*mut ExplicitManagementTestGrowPastLargeObjectThresholdTest),
    pub test_body: unsafe fn(*mut ExplicitManagementTestGrowPastLargeObjectThresholdTest),
    pub setup:
        unsafe fn(*mut ExplicitManagementTestGrowPastLargeObjectThresholdTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EXPLICIT_MANAGEMENT_TEST_GROW_PAST_LARGE_OBJECT_THRESHOLD_TEST_VTABLE: rt::Const<(
    rt::VTable<ExplicitManagementTestGrowPastLargeObjectThresholdTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ExplicitManagementTestGrowPastLargeObjectThresholdTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ExplicitManagementTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestGrowShrinkAtLABTest {
    pub base: ExplicitManagementTest,
}

rt::derives!(ExplicitManagementTestGrowShrinkAtLABTest, base: ExplicitManagementTest);

impl ExplicitManagementTestGrowShrinkAtLABTest {
    pub unsafe fn test_body(&self) {
        let o = make_garbage_collected::<DynamicallySized>(self.get_heap().get_allocation_handle());
        let header = HeapObjectHeader::from_object_mut(o.cast());
        assert_true!(
            !header.is_large_object::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            c"!header.IsLargeObject()",
            154
        );
        let size_of_o: usize = size_of::<DynamicallySized>();
        let delta: usize = 27;
        expect_true!(
            resize(o, AdditionalBytes::new(delta as u32)),
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            c"subtle::Resize(*o, AdditionalBytes(kDelta))",
            157
        );
        expect_eq!(
            Ptr::to(&mut round_up::<8>(size_of::<DynamicallySized>() + 27)),
            Ptr::to(&mut header.object_size::<{ AccessMode::NonAtomic as u8 }>()),
            usize,
            usize,
            c"RoundUp<kAllocationGranularity>(size_of_o + kDelta)",
            c"header.ObjectSize()",
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            159
        );
        expect_true!(
            resize(o, AdditionalBytes::new(0)),
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            c"subtle::Resize(*o, AdditionalBytes(0))",
            160
        );
        expect_eq_2!(
            Ptr::to(&mut round_up::<8>(size_of_o)),
            Ptr::to(&mut header.object_size::<{ AccessMode::NonAtomic as u8 }>()),
            usize,
            usize,
            c"RoundUp<kAllocationGranularity>(size_of_o)",
            c"header.ObjectSize()",
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            161
        );
    }
}

pub static EXPLICIT_MANAGEMENT_TEST_GROW_SHRINK_AT_LAB_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_explicit_management_test_grow_shrink_at_lab_test_test_info() {
    *EXPLICIT_MANAGEMENT_TEST_GROW_SHRINK_AT_LAB_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ExplicitManagementTest".p(), rt::zeroed!(allocator<i8>))).0), c"GrowShrinkAtLAB".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 150)).0), get_type_id_explicit_management_test(), SuiteApiResolver::<ExplicitManagementTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), 150), SuiteApiResolver::<ExplicitManagementTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), 150), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrExplicitManagementTestGrowShrinkAtLABTest>(TestFactoryImpl::<ExplicitManagementTestGrowShrinkAtLABTest>::new_explicit_management_test_grow_shrink_at_lab_test())).0).release().cast())
    };
}

impl ExplicitManagementTestGrowShrinkAtLABTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ExplicitManagementTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EXPLICIT_MANAGEMENT_TEST_GROW_SHRINK_AT_LAB_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ExplicitManagementTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestGrowShrinkAtLABTestVtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTestGrowShrinkAtLABTest),
    pub delete: unsafe fn(*mut ExplicitManagementTestGrowShrinkAtLABTest),
    pub set_up: unsafe fn(*mut ExplicitManagementTestGrowShrinkAtLABTest),
    pub tear_down: unsafe fn(*mut ExplicitManagementTestGrowShrinkAtLABTest),
    pub test_body: unsafe fn(*mut ExplicitManagementTestGrowShrinkAtLABTest),
    pub setup: unsafe fn(*mut ExplicitManagementTestGrowShrinkAtLABTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EXPLICIT_MANAGEMENT_TEST_GROW_SHRINK_AT_LAB_TEST_VTABLE: rt::Const<(
    rt::VTable<ExplicitManagementTestGrowShrinkAtLABTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ExplicitManagementTestGrowShrinkAtLABTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ExplicitManagementTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestShrinkFreeListTest {
    pub base: ExplicitManagementTest,
}

rt::derives!(ExplicitManagementTestShrinkFreeListTest, base: ExplicitManagementTest);

impl ExplicitManagementTestShrinkFreeListTest {
    pub unsafe fn test_body(&self) {
        let o = make_garbage_collected_with_additional_bytes::<DynamicallySized>(
            self.get_heap().get_allocation_handle(),
            AdditionalBytes::new(ObjectAllocator::SMALLEST_SPACE_SIZE as u32),
        );
        let space = NormalPageSpace::from_mut(BasePage::from_payload_mut(o.cast()).space());
        // Force returning to free list by removing the LAB.
        self.reset_linear_allocation_buffers();
        let header = HeapObjectHeader::from_object_mut(o.cast());
        assert_true!(
            !header.is_large_object::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            c"!header.IsLargeObject()",
            172
        );
        let size_of_o: usize = size_of::<DynamicallySized>();
        expect_true!(
            resize(o, AdditionalBytes::new(0)),
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            c"subtle::Resize(*o, AdditionalBytes(0))",
            174
        );
        expect_eq!(
            Ptr::to(&mut round_up::<8>(size_of_o)),
            Ptr::to(&mut header.object_size::<{ AccessMode::NonAtomic as u8 }>()),
            usize,
            usize,
            c"RoundUp<kAllocationGranularity>(size_of_o)",
            c"header.ObjectSize()",
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            175
        );
        expect_true_2!(
            space.free_list().contains_for_testing(FreeListBlock {
                address: header.object_end().cast(),
                size: ObjectAllocator::SMALLEST_SPACE_SIZE
            }),
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            c"space.free_list().ContainsForTesting( {header.ObjectEnd(), ObjectAllocator::kSmallestSpaceSize})",
            177
        );
    }
}

pub static EXPLICIT_MANAGEMENT_TEST_SHRINK_FREE_LIST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_explicit_management_test_shrink_free_list_test_test_info() {
    *EXPLICIT_MANAGEMENT_TEST_SHRINK_FREE_LIST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ExplicitManagementTest".p(), rt::zeroed!(allocator<i8>))).0), c"ShrinkFreeList".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 164)).0), get_type_id_explicit_management_test(), SuiteApiResolver::<ExplicitManagementTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), 164), SuiteApiResolver::<ExplicitManagementTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), 164), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrExplicitManagementTestShrinkFreeListTest>(TestFactoryImpl::<ExplicitManagementTestShrinkFreeListTest>::new_explicit_management_test_shrink_free_list_test())).0).release().cast())
    };
}

impl ExplicitManagementTestShrinkFreeListTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ExplicitManagementTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EXPLICIT_MANAGEMENT_TEST_SHRINK_FREE_LIST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ExplicitManagementTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestShrinkFreeListTestVtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTestShrinkFreeListTest),
    pub delete: unsafe fn(*mut ExplicitManagementTestShrinkFreeListTest),
    pub set_up: unsafe fn(*mut ExplicitManagementTestShrinkFreeListTest),
    pub tear_down: unsafe fn(*mut ExplicitManagementTestShrinkFreeListTest),
    pub test_body: unsafe fn(*mut ExplicitManagementTestShrinkFreeListTest),
    pub setup: unsafe fn(*mut ExplicitManagementTestShrinkFreeListTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EXPLICIT_MANAGEMENT_TEST_SHRINK_FREE_LIST_TEST_VTABLE: rt::Const<(
    rt::VTable<ExplicitManagementTestShrinkFreeListTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ExplicitManagementTestShrinkFreeListTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ExplicitManagementTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest {
    pub base: ExplicitManagementTest,
}

rt::derives!(ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest, base: ExplicitManagementTest);

impl ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest {
    pub unsafe fn test_body(&self) {
        let o = make_garbage_collected_with_additional_bytes::<DynamicallySized>(
            self.get_heap().get_allocation_handle(),
            AdditionalBytes::new((ObjectAllocator::SMALLEST_SPACE_SIZE - 1) as u32),
        );
        let space = NormalPageSpace::from_mut(BasePage::from_payload_mut(o.cast()).space());
        // Force returning to free list by removing the LAB.
        self.reset_linear_allocation_buffers();
        let header = HeapObjectHeader::from_object_mut(o.cast());
        assert_true!(
            !header.is_large_object::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            c"!header.IsLargeObject()",
            188
        );
        let size_of_o: usize = size_of::<DynamicallySized>();
        expect_true!(
            resize(o, AdditionalBytes::new(0)),
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            c"subtle::Resize(*o, AdditionalBytes(0))",
            190
        );
        expect_eq!(
            Ptr::to(&mut round_up::<8>(size_of::<DynamicallySized>() + ObjectAllocator::SMALLEST_SPACE_SIZE - 1)),
            Ptr::to(&mut header.object_size::<{ AccessMode::NonAtomic as u8 }>()),
            usize,
            usize,
            c"RoundUp<kAllocationGranularity>( size_of_o + ObjectAllocator::kSmallestSpaceSize - 1)",
            c"header.ObjectSize()",
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            193
        );
        expect_false_2!(space.free_list().contains_for_testing(FreeListBlock { address: header.object_start().add(round_up::<8>(size_of_o)).cast(), size: ObjectAllocator::SMALLEST_SPACE_SIZE - 1 }), c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc", c"space.free_list().ContainsForTesting( {header.ObjectStart() + RoundUp<kAllocationGranularity>(size_of_o), ObjectAllocator::kSmallestSpaceSize - 1})", 196);
    }
}

pub static EXPLICIT_MANAGEMENT_TEST_SHRINK_FREE_LIST_BAILOUT_AVOID_FRAGMENTATION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_explicit_management_test_shrink_free_list_bailout_avoid_fragmentation_test_test_info() {
    *EXPLICIT_MANAGEMENT_TEST_SHRINK_FREE_LIST_BAILOUT_AVOID_FRAGMENTATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ExplicitManagementTest".p(), rt::zeroed!(allocator<i8>))).0), c"ShrinkFreeListBailoutAvoidFragmentation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 180)).0), get_type_id_explicit_management_test(), SuiteApiResolver::<ExplicitManagementTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), 180), SuiteApiResolver::<ExplicitManagementTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), 180), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest>(TestFactoryImpl::<ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest>::new_explicit_management_test_shrink_free_list_bailout_avoid_fragmentation_test())).0).release().cast())
    };
}

impl ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ExplicitManagementTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EXPLICIT_MANAGEMENT_TEST_SHRINK_FREE_LIST_BAILOUT_AVOID_FRAGMENTATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ExplicitManagementTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTestVtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest),
    pub delete: unsafe fn(*mut ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest),
    pub set_up: unsafe fn(*mut ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest),
    pub tear_down: unsafe fn(*mut ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest),
    pub test_body: unsafe fn(*mut ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest),
    pub setup: unsafe fn(
        *mut ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EXPLICIT_MANAGEMENT_TEST_SHRINK_FREE_LIST_BAILOUT_AVOID_FRAGMENTATION_TEST_VTABLE: rt::Const<(
    rt::VTable<ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ExplicitManagementTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestResizeBailsOutDuringGCTest {
    pub base: ExplicitManagementTest,
}

rt::derives!(ExplicitManagementTestResizeBailsOutDuringGCTest, base: ExplicitManagementTest);

impl ExplicitManagementTestResizeBailsOutDuringGCTest {
    pub unsafe fn test_body(&self) {
        let o = make_garbage_collected_with_additional_bytes::<DynamicallySized>(
            self.get_heap().get_allocation_handle(),
            AdditionalBytes::new((ObjectAllocator::SMALLEST_SPACE_SIZE - 1) as u32),
        );
        let heap = BasePage::from_payload_mut(o.cast()).heap();
        heap.set_in_atomic_pause_for_testing(true);
        let allocated_size_before = self.allocated_object_size();
        // Grow:
        expect_false!(
            resize(o, AdditionalBytes::new(ObjectAllocator::SMALLEST_SPACE_SIZE as u32)),
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            c"subtle::Resize(*o, AdditionalBytes(ObjectAllocator::kSmallestSpaceSize))",
            208
        );
        // Shrink:
        expect_false!(
            resize(o, AdditionalBytes::new(0)),
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            c"subtle::Resize(*o, AdditionalBytes(0))",
            210
        );
        expect_eq!(
            allocated_size_before.p(),
            Ptr::to(&mut self.allocated_object_size()),
            usize,
            usize,
            c"allocated_size_before",
            c"AllocatedObjectSize()",
            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc",
            211
        );
        heap.set_in_atomic_pause_for_testing(false);
    }
}

pub static EXPLICIT_MANAGEMENT_TEST_RESIZE_BAILS_OUT_DURING_GC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_explicit_management_test_resize_bails_out_during_gc_test_test_info() {
    *EXPLICIT_MANAGEMENT_TEST_RESIZE_BAILS_OUT_DURING_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ExplicitManagementTest".p(), rt::zeroed!(allocator<i8>))).0), c"ResizeBailsOutDuringGC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 199)).0), get_type_id_explicit_management_test(), SuiteApiResolver::<ExplicitManagementTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), 199), SuiteApiResolver::<ExplicitManagementTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".p(), 199), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrExplicitManagementTestResizeBailsOutDuringGCTest>(TestFactoryImpl::<ExplicitManagementTestResizeBailsOutDuringGCTest>::new_explicit_management_test_resize_bails_out_during_gc_test())).0).release().cast())
    };
}

impl ExplicitManagementTestResizeBailsOutDuringGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ExplicitManagementTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EXPLICIT_MANAGEMENT_TEST_RESIZE_BAILS_OUT_DURING_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ExplicitManagementTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestResizeBailsOutDuringGCTestVtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTestResizeBailsOutDuringGCTest),
    pub delete: unsafe fn(*mut ExplicitManagementTestResizeBailsOutDuringGCTest),
    pub set_up: unsafe fn(*mut ExplicitManagementTestResizeBailsOutDuringGCTest),
    pub tear_down: unsafe fn(*mut ExplicitManagementTestResizeBailsOutDuringGCTest),
    pub test_body: unsafe fn(*mut ExplicitManagementTestResizeBailsOutDuringGCTest),
    pub setup: unsafe fn(*mut ExplicitManagementTestResizeBailsOutDuringGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EXPLICIT_MANAGEMENT_TEST_RESIZE_BAILS_OUT_DURING_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<ExplicitManagementTestResizeBailsOutDuringGCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ExplicitManagementTestResizeBailsOutDuringGCTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ExplicitManagementTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
