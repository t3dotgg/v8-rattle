// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/explicit-management-unittest.cc

use crate::include::cppgc::heap;
use crate::include::cppgc::allocation::{
    AdditionalBytes, CanContainMixins, MakeGarbageCollectedTraitInternalAllocationDispatcher,
    make_garbage_collected_allocation_handle_3, make_garbage_collected_with_additional_bytes,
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
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::macros::round_up;
use crate::src::heap::cppgc_internal::free_list::{FreeList, FreeListBlock};
use crate::src::heap::cppgc_internal::globals::{AccessMode, LARGE_OBJECT_SIZE_THRESHOLD};
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage};
use crate::src::heap::cppgc_internal::heap_space::NormalPageSpace;
use crate::src::heap::cppgc_internal::object_allocator::ObjectAllocator;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_explicit_management_test;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest {
    pub base: TestWithHeap,
}

impl ExplicitManagementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const EXPLICIT_MANAGEMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }

    #[inline]
    pub unsafe fn allocated_object_size(this: *const Self) -> usize {
        let heap = Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap));
        StatsCollector::notify_safe_point_for_testing(HeapBase::stats_collector(heap as *mut HeapBase));
        StatsCollector::allocated_object_size(HeapBase::stats_collector(heap as *mut HeapBase))
    }

    #[inline]
    pub unsafe fn reset_linear_allocation_buffers(this: *const Self) {
        ObjectAllocator::reset_linear_allocation_buffers(HeapBase::object_allocator(
            Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)) as *mut HeapBase,
        ));
    }

    #[inline]
    pub unsafe fn tear_down(this: *mut Self) {
        TestWithHeap::precise_gc(this as *mut TestWithHeap);
        Test::tear_down(&raw mut (*(this as *mut TestWithHeap)).base.base);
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
        type_info: std::ptr::null(),
        slots: ExplicitManagementTestVtable {
            destroy: ExplicitManagementTest::destroy,
            delete: |p0| unsafe {
                ExplicitManagementTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: ExplicitManagementTest::tear_down,
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl ExplicitManagementTestFreeRegularObjectToLABTest {
    pub unsafe fn test_body(this: *mut Self) {
        let o = make_garbage_collected_allocation_handle_3::<
            DynamicallySized,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<DynamicallySized, { CanContainMixins::No as i32 }>,
            0,
        >(heap::Heap::get_allocation_handle(TestWithHeap::get_heap(&raw const (*this).base.base)));
        let space = NormalPageSpace::from(BasePage::space(BasePage::from_payload(o as *mut rt::c_void)))
            as *const NormalPageSpace;
        let lab = NormalPageSpace::linear_allocation_buffer_const(space);
        let header = HeapObjectHeader::from_object(o as *mut rt::c_void);
        let size = HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header);
        let needle = header as *mut u8;
        // Test checks freeing to LAB.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u8_ptr_u8(
                &raw mut gtest_ar,
                c"lab.start()".as_ptr(),
                c"header.ObjectEnd()".as_ptr(),
                &(*lab).start(),
                &HeapObjectHeader::object_end(header),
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
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let lab_size_before_free = (*lab).size();
        let allocated_size_before =
            ExplicitManagementTest::allocated_object_size(this as *const ExplicitManagementTest);
        free_unreferenced_object::<DynamicallySized>(TestWithHeap::get_heap_handle(&raw const (*this).base.base), o);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u8_ptr_u8(
                &raw mut gtest_ar,
                c"lab.start()".as_ptr(),
                c"reinterpret_cast<Address>(needle)".as_ptr(),
                &(*lab).start(),
                &{ needle },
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
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"lab_size_before_free + size".as_ptr(),
                c"lab.size()".as_ptr(),
                &lab_size_before_free.wrapping_add(size),
                &(*lab).size(),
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
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // LAB is included in allocated object size, so no change is expected.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"allocated_size_before".as_ptr(),
                c"AllocatedObjectSize()".as_ptr(),
                &raw const allocated_size_before,
                &ExplicitManagementTest::allocated_object_size(this as *const ExplicitManagementTest),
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
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        65,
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
                    assertion_result: AssertionResult::from_bool(FreeList::contains_for_testing(
                        NormalPageSpace::free_list_const(space),
                        FreeListBlock { address: needle as *mut rt::c_void, size }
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
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        66,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"space.free_list().ContainsForTesting({needle, size})".as_ptr(),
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

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrExplicitManagementTestFreeRegularObjectToLABTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ExplicitManagementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FreeRegularObjectToLAB".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    49,
                );
                t_2.live()
            },
            get_type_id_explicit_management_test(),
            SuiteApiResolver::<ExplicitManagementTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver::<ExplicitManagementTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                49,
            ),
            UniquePtrExplicitManagementTestFreeRegularObjectToLABTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ExplicitManagementTestFreeRegularObjectToLABTest>>(TestFactoryImplVtable::<ExplicitManagementTestFreeRegularObjectToLABTest>::new_explicit_management_test_free_regular_object_to_lab_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ExplicitManagementTestFreeRegularObjectToLABTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ExplicitManagementTest::construct(this as *mut ExplicitManagementTest);
        *(this as *mut *const rt::Table) =
            &raw const EXPLICIT_MANAGEMENT_TEST_FREE_REGULAR_OBJECT_TO_LAB_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExplicitManagementTest::destroy(this as *mut ExplicitManagementTest); }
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
    type_info: std::ptr::null(),
    slots: ExplicitManagementTestFreeRegularObjectToLABTestVtable {
        destroy: ExplicitManagementTestFreeRegularObjectToLABTest::destroy,
        delete: |p0| unsafe {
            ExplicitManagementTestFreeRegularObjectToLABTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ExplicitManagementTest::tear_down(p0 as *mut ExplicitManagementTest) },
        test_body: ExplicitManagementTestFreeRegularObjectToLABTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestFreeRegularObjectToFreeListTest {
    pub base: ExplicitManagementTest,
}

impl ExplicitManagementTestFreeRegularObjectToFreeListTest {
    pub unsafe fn test_body(this: *mut Self) {
        let o = make_garbage_collected_allocation_handle_3::<
            DynamicallySized,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<DynamicallySized, { CanContainMixins::No as i32 }>,
            0,
        >(heap::Heap::get_allocation_handle(TestWithHeap::get_heap(&raw const (*this).base.base)));
        let space = NormalPageSpace::from(BasePage::space(BasePage::from_payload(o as *mut rt::c_void)))
            as *const NormalPageSpace;
        let lab = NormalPageSpace::linear_allocation_buffer_const(space);
        let header = HeapObjectHeader::from_object(o as *mut rt::c_void);
        let size = HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header);
        let needle = header as *mut u8;
        // Test checks freeing to free list.
        ExplicitManagementTest::reset_linear_allocation_buffers(this as *const ExplicitManagementTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u8_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"lab.start()".as_ptr(),
                c"nullptr".as_ptr(),
                &(*lab).start(),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let allocated_size_before =
            ExplicitManagementTest::allocated_object_size(this as *const ExplicitManagementTest);
        free_unreferenced_object::<DynamicallySized>(TestWithHeap::get_heap_handle(&raw const (*this).base.base), o);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u8_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"lab.start()".as_ptr(),
                c"nullptr".as_ptr(),
                &(*lab).start(),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"allocated_size_before - size".as_ptr(),
                c"AllocatedObjectSize()".as_ptr(),
                &allocated_size_before.wrapping_sub(size),
                &ExplicitManagementTest::allocated_object_size(this as *const ExplicitManagementTest),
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
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        83,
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
                    assertion_result: AssertionResult::from_bool(FreeList::contains_for_testing(
                        NormalPageSpace::free_list_const(space),
                        FreeListBlock { address: needle as *mut rt::c_void, size }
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
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        84,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"space.free_list().ContainsForTesting({needle, size})".as_ptr(),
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

pub static EXPLICIT_MANAGEMENT_TEST_FREE_REGULAR_OBJECT_TO_FREE_LIST_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_explicit_management_test_free_regular_object_to_free_list_test_test_info() {
    *EXPLICIT_MANAGEMENT_TEST_FREE_REGULAR_OBJECT_TO_FREE_LIST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrExplicitManagementTestFreeRegularObjectToFreeListTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ExplicitManagementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FreeRegularObjectToFreeList".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            get_type_id_explicit_management_test(),
            SuiteApiResolver::<ExplicitManagementTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<ExplicitManagementTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                69,
            ),
            UniquePtrExplicitManagementTestFreeRegularObjectToFreeListTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ExplicitManagementTestFreeRegularObjectToFreeListTest>>(TestFactoryImplVtable::<ExplicitManagementTestFreeRegularObjectToFreeListTest>::new_explicit_management_test_free_regular_object_to_free_list_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ExplicitManagementTestFreeRegularObjectToFreeListTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ExplicitManagementTest::construct(this as *mut ExplicitManagementTest);
        *(this as *mut *const rt::Table) =
            &raw const EXPLICIT_MANAGEMENT_TEST_FREE_REGULAR_OBJECT_TO_FREE_LIST_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExplicitManagementTest::destroy(this as *mut ExplicitManagementTest); }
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
    type_info: std::ptr::null(),
    slots: ExplicitManagementTestFreeRegularObjectToFreeListTestVtable {
        destroy: ExplicitManagementTestFreeRegularObjectToFreeListTest::destroy,
        delete: |p0| unsafe {
            ExplicitManagementTestFreeRegularObjectToFreeListTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ExplicitManagementTest::tear_down(p0 as *mut ExplicitManagementTest) },
        test_body: ExplicitManagementTestFreeRegularObjectToFreeListTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestFreeLargeObjectTest {
    pub base: ExplicitManagementTest,
}

impl ExplicitManagementTestFreeLargeObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let o = make_garbage_collected_with_additional_bytes::<DynamicallySized>(
            heap::Heap::get_allocation_handle(TestWithHeap::get_heap(&raw const (*this).base.base)),
            AdditionalBytes::new(LARGE_OBJECT_SIZE_THRESHOLD as u32),
        );
        let page = BasePage::from_payload(o as *mut rt::c_void) as *const BasePage;
        let heap = BasePage::heap(page);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BasePage::is_large(page)),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        93,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"page->is_large()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let needle = o as *const u8;
        let size = LargePage::payload_size(LargePage::from_2(page));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_2::<u8>(PageBackend::lookup(
                        HeapBase::page_backend(heap),
                        needle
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
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        96,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap.page_backend()->Lookup(needle)".as_ptr(),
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
        let allocated_size_before =
            ExplicitManagementTest::allocated_object_size(this as *const ExplicitManagementTest);
        free_unreferenced_object::<DynamicallySized>(TestWithHeap::get_heap_handle(&raw const (*this).base.base), o);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_2::<u8>(PageBackend::lookup(
                        HeapBase::page_backend(heap),
                        needle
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
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        99,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap.page_backend()->Lookup(needle)".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"allocated_size_before - size".as_ptr(),
                c"AllocatedObjectSize()".as_ptr(),
                &allocated_size_before.wrapping_sub(size),
                &ExplicitManagementTest::allocated_object_size(this as *const ExplicitManagementTest),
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
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EXPLICIT_MANAGEMENT_TEST_FREE_LARGE_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_explicit_management_test_free_large_object_test_test_info() {
    *EXPLICIT_MANAGEMENT_TEST_FREE_LARGE_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrExplicitManagementTestFreeLargeObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ExplicitManagementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FreeLargeObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    87,
                );
                t_2.live()
            },
            get_type_id_explicit_management_test(),
            SuiteApiResolver::<ExplicitManagementTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                87,
            ),
            SuiteApiResolver::<ExplicitManagementTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                87,
            ),
            UniquePtrExplicitManagementTestFreeLargeObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ExplicitManagementTestFreeLargeObjectTest>>(TestFactoryImplVtable::<ExplicitManagementTestFreeLargeObjectTest>::new_explicit_management_test_free_large_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ExplicitManagementTestFreeLargeObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ExplicitManagementTest::construct(this as *mut ExplicitManagementTest);
        *(this as *mut *const rt::Table) =
            &raw const EXPLICIT_MANAGEMENT_TEST_FREE_LARGE_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExplicitManagementTest::destroy(this as *mut ExplicitManagementTest); }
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
    type_info: std::ptr::null(),
    slots: ExplicitManagementTestFreeLargeObjectTestVtable {
        destroy: ExplicitManagementTestFreeLargeObjectTest::destroy,
        delete: |p0| unsafe {
            ExplicitManagementTestFreeLargeObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ExplicitManagementTest::tear_down(p0 as *mut ExplicitManagementTest) },
        test_body: ExplicitManagementTestFreeLargeObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestFreeBailsOutDuringGCTest {
    pub base: ExplicitManagementTest,
}

impl ExplicitManagementTestFreeBailsOutDuringGCTest {
    pub unsafe fn test_body(this: *mut Self) {
        let snapshot_before = ExplicitManagementTest::allocated_object_size(this as *const ExplicitManagementTest);
        let o = make_garbage_collected_allocation_handle_3::<
            DynamicallySized,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<DynamicallySized, { CanContainMixins::No as i32 }>,
            0,
        >(heap::Heap::get_allocation_handle(TestWithHeap::get_heap(&raw const (*this).base.base)));
        let heap = BasePage::heap(BasePage::from_payload(o as *mut rt::c_void));
        HeapBase::set_in_atomic_pause_for_testing(heap, true);
        let allocated_size_before =
            ExplicitManagementTest::allocated_object_size(this as *const ExplicitManagementTest);
        free_unreferenced_object::<DynamicallySized>(TestWithHeap::get_heap_handle(&raw const (*this).base.base), o);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"allocated_size_before".as_ptr(),
                c"AllocatedObjectSize()".as_ptr(),
                &raw const allocated_size_before,
                &ExplicitManagementTest::allocated_object_size(this as *const ExplicitManagementTest),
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
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        HeapBase::set_in_atomic_pause_for_testing(heap, false);
        ExplicitManagementTest::reset_linear_allocation_buffers(this as *const ExplicitManagementTest);
        free_unreferenced_object::<DynamicallySized>(TestWithHeap::get_heap_handle(&raw const (*this).base.base), o);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"snapshot_before".as_ptr(),
                c"AllocatedObjectSize()".as_ptr(),
                &raw const snapshot_before,
                &ExplicitManagementTest::allocated_object_size(this as *const ExplicitManagementTest),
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
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        115,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EXPLICIT_MANAGEMENT_TEST_FREE_BAILS_OUT_DURING_GC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_explicit_management_test_free_bails_out_during_gc_test_test_info() {
    *EXPLICIT_MANAGEMENT_TEST_FREE_BAILS_OUT_DURING_GC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrExplicitManagementTestFreeBailsOutDuringGCTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ExplicitManagementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FreeBailsOutDuringGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    103,
                );
                t_2.live()
            },
            get_type_id_explicit_management_test(),
            SuiteApiResolver::<ExplicitManagementTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                103,
            ),
            SuiteApiResolver::<ExplicitManagementTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                103,
            ),
            UniquePtrExplicitManagementTestFreeBailsOutDuringGCTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ExplicitManagementTestFreeBailsOutDuringGCTest>>(TestFactoryImplVtable::<ExplicitManagementTestFreeBailsOutDuringGCTest>::new_explicit_management_test_free_bails_out_during_gc_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ExplicitManagementTestFreeBailsOutDuringGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ExplicitManagementTest::construct(this as *mut ExplicitManagementTest);
        *(this as *mut *const rt::Table) =
            &raw const EXPLICIT_MANAGEMENT_TEST_FREE_BAILS_OUT_DURING_GC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExplicitManagementTest::destroy(this as *mut ExplicitManagementTest); }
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
    type_info: std::ptr::null(),
    slots: ExplicitManagementTestFreeBailsOutDuringGCTestVtable {
        destroy: ExplicitManagementTestFreeBailsOutDuringGCTest::destroy,
        delete: |p0| unsafe {
            ExplicitManagementTestFreeBailsOutDuringGCTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ExplicitManagementTest::tear_down(p0 as *mut ExplicitManagementTest) },
        test_body: ExplicitManagementTestFreeBailsOutDuringGCTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestGrowAtLABTest {
    pub base: ExplicitManagementTest,
}

impl ExplicitManagementTestGrowAtLABTest {
    pub unsafe fn test_body(this: *mut Self) {
        let o = make_garbage_collected_allocation_handle_3::<
            DynamicallySized,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<DynamicallySized, { CanContainMixins::No as i32 }>,
            0,
        >(heap::Heap::get_allocation_handle(TestWithHeap::get_heap(&raw const (*this).base.base)));
        let header = HeapObjectHeader::from_object(o as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!HeapObjectHeader::is_large_object::<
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        122,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!header.IsLargeObject()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let first_delta: usize = 8;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(resize::<DynamicallySized>(
                        o,
                        AdditionalBytes::new(first_delta as u32)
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
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        125,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::Resize(*o, AdditionalBytes(kFirstDelta))".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"RoundUp<kAllocationGranularity>(size_of_o + kFirstDelta)".as_ptr(),
                c"header.ObjectSize()".as_ptr(),
                &round_up::<8>(size_of::<DynamicallySized>() + 8),
                &HeapObjectHeader::object_size::<{ AccessMode::NonAtomic as u8 }>(header),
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
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let second_delta: usize = 9;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(resize::<DynamicallySized>(
                        o,
                        AdditionalBytes::new(second_delta as u32)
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
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        129,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::Resize(*o, AdditionalBytes(kSecondDelta))".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"RoundUp<kAllocationGranularity>(size_of_o + kSecondDelta)".as_ptr(),
                c"header.ObjectSize()".as_ptr(),
                &round_up::<8>(size_of::<DynamicallySized>() + 9),
                &HeapObjectHeader::object_size::<{ AccessMode::NonAtomic as u8 }>(header),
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
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Second round didn't actually grow object because alignment restrictions
        // already forced it to be large enough on the first Grow().
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"RoundUp<kAllocationGranularity>(size_of_o + kFirstDelta)".as_ptr(),
                c"RoundUp<kAllocationGranularity>(size_of_o + kSecondDelta)".as_ptr(),
                &round_up::<8>(size_of::<DynamicallySized>() + 8),
                &round_up::<8>(size_of::<DynamicallySized>() + 9),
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
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let third_delta: usize = 16;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(resize::<DynamicallySized>(
                        o,
                        AdditionalBytes::new(third_delta as u32)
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
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        137,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::Resize(*o, AdditionalBytes(kThirdDelta))".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"RoundUp<kAllocationGranularity>(size_of_o + kThirdDelta)".as_ptr(),
                c"header.ObjectSize()".as_ptr(),
                &round_up::<8>(size_of::<DynamicallySized>() + 16),
                &HeapObjectHeader::object_size::<{ AccessMode::NonAtomic as u8 }>(header),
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
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EXPLICIT_MANAGEMENT_TEST_GROW_AT_LAB_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_explicit_management_test_grow_at_lab_test_test_info() {
    *EXPLICIT_MANAGEMENT_TEST_GROW_AT_LAB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrExplicitManagementTestGrowAtLABTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ExplicitManagementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GrowAtLAB".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    118,
                );
                t_2.live()
            },
            get_type_id_explicit_management_test(),
            SuiteApiResolver::<ExplicitManagementTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                118,
            ),
            SuiteApiResolver::<ExplicitManagementTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                118,
            ),
            UniquePtrExplicitManagementTestGrowAtLABTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ExplicitManagementTestGrowAtLABTest>>(TestFactoryImplVtable::<ExplicitManagementTestGrowAtLABTest>::new_explicit_management_test_grow_at_lab_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ExplicitManagementTestGrowAtLABTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ExplicitManagementTest::construct(this as *mut ExplicitManagementTest);
        *(this as *mut *const rt::Table) =
            &raw const EXPLICIT_MANAGEMENT_TEST_GROW_AT_LAB_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExplicitManagementTest::destroy(this as *mut ExplicitManagementTest); }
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
    type_info: std::ptr::null(),
    slots: ExplicitManagementTestGrowAtLABTestVtable {
        destroy: ExplicitManagementTestGrowAtLABTest::destroy,
        delete: |p0| unsafe {
            ExplicitManagementTestGrowAtLABTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ExplicitManagementTest::tear_down(p0 as *mut ExplicitManagementTest) },
        test_body: ExplicitManagementTestGrowAtLABTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestGrowPastLargeObjectThresholdTest {
    pub base: ExplicitManagementTest,
}

impl ExplicitManagementTestGrowPastLargeObjectThresholdTest {
    pub unsafe fn test_body(this: *mut Self) {
        let o = make_garbage_collected_allocation_handle_3::<
            DynamicallySized,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<DynamicallySized, { CanContainMixins::No as i32 }>,
            0,
        >(heap::Heap::get_allocation_handle(TestWithHeap::get_heap(&raw const (*this).base.base)));
        let header = HeapObjectHeader::from_object(o as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!HeapObjectHeader::is_large_object::<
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        146,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!header.IsLargeObject()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(resize::<DynamicallySized>(
                        o,
                        AdditionalBytes::new(LARGE_OBJECT_SIZE_THRESHOLD as u32)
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
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        147,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::Resize(*o, AdditionalBytes(kLargeObjectSizeThreshold))".as_ptr(),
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

pub static EXPLICIT_MANAGEMENT_TEST_GROW_PAST_LARGE_OBJECT_THRESHOLD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_explicit_management_test_grow_past_large_object_threshold_test_test_info() {
    *EXPLICIT_MANAGEMENT_TEST_GROW_PAST_LARGE_OBJECT_THRESHOLD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrExplicitManagementTestGrowPastLargeObjectThresholdTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ExplicitManagementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GrowPastLargeObjectThreshold".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    142,
                );
                t_2.live()
            },
            get_type_id_explicit_management_test(),
            SuiteApiResolver::<ExplicitManagementTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                142,
            ),
            SuiteApiResolver::<ExplicitManagementTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                142,
            ),
            UniquePtrExplicitManagementTestGrowPastLargeObjectThresholdTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ExplicitManagementTestGrowPastLargeObjectThresholdTest>>(TestFactoryImplVtable::<ExplicitManagementTestGrowPastLargeObjectThresholdTest>::new_explicit_management_test_grow_past_large_object_threshold_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ExplicitManagementTestGrowPastLargeObjectThresholdTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ExplicitManagementTest::construct(this as *mut ExplicitManagementTest);
        *(this as *mut *const rt::Table) =
            &raw const EXPLICIT_MANAGEMENT_TEST_GROW_PAST_LARGE_OBJECT_THRESHOLD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExplicitManagementTest::destroy(this as *mut ExplicitManagementTest); }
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
    type_info: std::ptr::null(),
    slots: ExplicitManagementTestGrowPastLargeObjectThresholdTestVtable {
        destroy: ExplicitManagementTestGrowPastLargeObjectThresholdTest::destroy,
        delete: |p0| unsafe {
            ExplicitManagementTestGrowPastLargeObjectThresholdTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ExplicitManagementTest::tear_down(p0 as *mut ExplicitManagementTest) },
        test_body: ExplicitManagementTestGrowPastLargeObjectThresholdTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestGrowShrinkAtLABTest {
    pub base: ExplicitManagementTest,
}

impl ExplicitManagementTestGrowShrinkAtLABTest {
    pub unsafe fn test_body(this: *mut Self) {
        let o = make_garbage_collected_allocation_handle_3::<
            DynamicallySized,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<DynamicallySized, { CanContainMixins::No as i32 }>,
            0,
        >(heap::Heap::get_allocation_handle(TestWithHeap::get_heap(&raw const (*this).base.base)));
        let header = HeapObjectHeader::from_object(o as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!HeapObjectHeader::is_large_object::<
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        154,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!header.IsLargeObject()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let size_of_o: usize = size_of::<DynamicallySized>();
        let delta: usize = 27;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(resize::<DynamicallySized>(
                        o,
                        AdditionalBytes::new(delta as u32)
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
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        157,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::Resize(*o, AdditionalBytes(kDelta))".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"RoundUp<kAllocationGranularity>(size_of_o + kDelta)".as_ptr(),
                c"header.ObjectSize()".as_ptr(),
                &round_up::<8>(size_of::<DynamicallySized>() + 27),
                &HeapObjectHeader::object_size::<{ AccessMode::NonAtomic as u8 }>(header),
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
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        159,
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
                    assertion_result: AssertionResult::from_bool(resize::<DynamicallySized>(
                        o,
                        AdditionalBytes::new(0)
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
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        160,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::Resize(*o, AdditionalBytes(0))".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"RoundUp<kAllocationGranularity>(size_of_o)".as_ptr(),
                c"header.ObjectSize()".as_ptr(),
                &round_up::<8>(size_of_o),
                &HeapObjectHeader::object_size::<{ AccessMode::NonAtomic as u8 }>(header),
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
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EXPLICIT_MANAGEMENT_TEST_GROW_SHRINK_AT_LAB_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_explicit_management_test_grow_shrink_at_lab_test_test_info() {
    *EXPLICIT_MANAGEMENT_TEST_GROW_SHRINK_AT_LAB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrExplicitManagementTestGrowShrinkAtLABTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ExplicitManagementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GrowShrinkAtLAB".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    150,
                );
                t_2.live()
            },
            get_type_id_explicit_management_test(),
            SuiteApiResolver::<ExplicitManagementTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<ExplicitManagementTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                150,
            ),
            UniquePtrExplicitManagementTestGrowShrinkAtLABTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ExplicitManagementTestGrowShrinkAtLABTest>>(TestFactoryImplVtable::<ExplicitManagementTestGrowShrinkAtLABTest>::new_explicit_management_test_grow_shrink_at_lab_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ExplicitManagementTestGrowShrinkAtLABTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ExplicitManagementTest::construct(this as *mut ExplicitManagementTest);
        *(this as *mut *const rt::Table) =
            &raw const EXPLICIT_MANAGEMENT_TEST_GROW_SHRINK_AT_LAB_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExplicitManagementTest::destroy(this as *mut ExplicitManagementTest); }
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
    type_info: std::ptr::null(),
    slots: ExplicitManagementTestGrowShrinkAtLABTestVtable {
        destroy: ExplicitManagementTestGrowShrinkAtLABTest::destroy,
        delete: |p0| unsafe {
            ExplicitManagementTestGrowShrinkAtLABTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ExplicitManagementTest::tear_down(p0 as *mut ExplicitManagementTest) },
        test_body: ExplicitManagementTestGrowShrinkAtLABTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestShrinkFreeListTest {
    pub base: ExplicitManagementTest,
}

impl ExplicitManagementTestShrinkFreeListTest {
    pub unsafe fn test_body(this: *mut Self) {
        let o = make_garbage_collected_with_additional_bytes::<DynamicallySized>(
            heap::Heap::get_allocation_handle(TestWithHeap::get_heap(&raw const (*this).base.base)),
            AdditionalBytes::new(ObjectAllocator::SMALLEST_SPACE_SIZE as u32),
        );
        let space = NormalPageSpace::from(BasePage::space(BasePage::from_payload(o as *mut rt::c_void)))
            as *const NormalPageSpace;
        // Force returning to free list by removing the LAB.
        ExplicitManagementTest::reset_linear_allocation_buffers(this as *const ExplicitManagementTest);
        let header = HeapObjectHeader::from_object(o as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!HeapObjectHeader::is_large_object::<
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        172,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!header.IsLargeObject()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let size_of_o: usize = size_of::<DynamicallySized>();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(resize::<DynamicallySized>(
                        o,
                        AdditionalBytes::new(0)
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
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        174,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::Resize(*o, AdditionalBytes(0))".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"RoundUp<kAllocationGranularity>(size_of_o)".as_ptr(),
                c"header.ObjectSize()".as_ptr(),
                &round_up::<8>(size_of_o),
                &HeapObjectHeader::object_size::<{ AccessMode::NonAtomic as u8 }>(header),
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
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        175,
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
                    assertion_result: AssertionResult::from_bool(FreeList::contains_for_testing(
                        NormalPageSpace::free_list_const(space),
                        FreeListBlock {
                            address: HeapObjectHeader::object_end(header) as *mut rt::c_void,
                            size: ObjectAllocator::SMALLEST_SPACE_SIZE
                        }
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
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        177,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"space.free_list().ContainsForTesting( {header.ObjectEnd(), ObjectAllocator::kSmallestSpaceSize})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static EXPLICIT_MANAGEMENT_TEST_SHRINK_FREE_LIST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_explicit_management_test_shrink_free_list_test_test_info() {
    *EXPLICIT_MANAGEMENT_TEST_SHRINK_FREE_LIST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrExplicitManagementTestShrinkFreeListTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ExplicitManagementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ShrinkFreeList".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    164,
                );
                t_2.live()
            },
            get_type_id_explicit_management_test(),
            SuiteApiResolver::<ExplicitManagementTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                164,
            ),
            SuiteApiResolver::<ExplicitManagementTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                164,
            ),
            UniquePtrExplicitManagementTestShrinkFreeListTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ExplicitManagementTestShrinkFreeListTest>>(TestFactoryImplVtable::<ExplicitManagementTestShrinkFreeListTest>::new_explicit_management_test_shrink_free_list_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ExplicitManagementTestShrinkFreeListTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ExplicitManagementTest::construct(this as *mut ExplicitManagementTest);
        *(this as *mut *const rt::Table) =
            &raw const EXPLICIT_MANAGEMENT_TEST_SHRINK_FREE_LIST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExplicitManagementTest::destroy(this as *mut ExplicitManagementTest); }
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
    type_info: std::ptr::null(),
    slots: ExplicitManagementTestShrinkFreeListTestVtable {
        destroy: ExplicitManagementTestShrinkFreeListTest::destroy,
        delete: |p0| unsafe {
            ExplicitManagementTestShrinkFreeListTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ExplicitManagementTest::tear_down(p0 as *mut ExplicitManagementTest) },
        test_body: ExplicitManagementTestShrinkFreeListTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest {
    pub base: ExplicitManagementTest,
}

impl ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let o = make_garbage_collected_with_additional_bytes::<DynamicallySized>(
            heap::Heap::get_allocation_handle(TestWithHeap::get_heap(&raw const (*this).base.base)),
            AdditionalBytes::new((ObjectAllocator::SMALLEST_SPACE_SIZE - 1) as u32),
        );
        let space = NormalPageSpace::from(BasePage::space(BasePage::from_payload(o as *mut rt::c_void)))
            as *const NormalPageSpace;
        // Force returning to free list by removing the LAB.
        ExplicitManagementTest::reset_linear_allocation_buffers(this as *const ExplicitManagementTest);
        let header = HeapObjectHeader::from_object(o as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!HeapObjectHeader::is_large_object::<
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        188,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!header.IsLargeObject()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let size_of_o: usize = size_of::<DynamicallySized>();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(resize::<DynamicallySized>(
                        o,
                        AdditionalBytes::new(0)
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
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        190,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::Resize(*o, AdditionalBytes(0))".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"RoundUp<kAllocationGranularity>( size_of_o + ObjectAllocator::kSmallestSpaceSize - 1)".as_ptr(),
                c"header.ObjectSize()".as_ptr(),
                &round_up::<8>(size_of::<DynamicallySized>() + ObjectAllocator::SMALLEST_SPACE_SIZE - 1),
                &HeapObjectHeader::object_size::<{ AccessMode::NonAtomic as u8 }>(header),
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
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        193,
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
                    assertion_result: AssertionResult::from_bool(FreeList::contains_for_testing(
                        NormalPageSpace::free_list_const(space),
                        FreeListBlock {
                            address: HeapObjectHeader::object_start(header).add(round_up::<8>(size_of_o))
                                as *mut rt::c_void,
                            size: ObjectAllocator::SMALLEST_SPACE_SIZE - 1
                        }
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
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        196,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"space.free_list().ContainsForTesting( {header.ObjectStart() + RoundUp<kAllocationGranularity>(size_of_o), ObjectAllocator::kSmallestSpaceSize - 1})".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static EXPLICIT_MANAGEMENT_TEST_SHRINK_FREE_LIST_BAILOUT_AVOID_FRAGMENTATION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_explicit_management_test_shrink_free_list_bailout_avoid_fragmentation_test_test_info() {
    *EXPLICIT_MANAGEMENT_TEST_SHRINK_FREE_LIST_BAILOUT_AVOID_FRAGMENTATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ExplicitManagementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ShrinkFreeListBailoutAvoidFragmentation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    180,
                );
                t_2.live()
            },
            get_type_id_explicit_management_test(),
            SuiteApiResolver::<ExplicitManagementTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                180,
            ),
            SuiteApiResolver::<ExplicitManagementTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                180,
            ),
            UniquePtrExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest>>(TestFactoryImplVtable::<ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest>::new_explicit_management_test_shrink_free_list_bailout_avoid_fragmentation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ExplicitManagementTest::construct(this as *mut ExplicitManagementTest);
        *(this as *mut *const rt::Table) =
            &raw const EXPLICIT_MANAGEMENT_TEST_SHRINK_FREE_LIST_BAILOUT_AVOID_FRAGMENTATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExplicitManagementTest::destroy(this as *mut ExplicitManagementTest); }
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
    type_info: std::ptr::null(),
    slots: ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTestVtable {
        destroy: ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest::destroy,
        delete: |p0| unsafe {
            ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ExplicitManagementTest::tear_down(p0 as *mut ExplicitManagementTest) },
        test_body: ExplicitManagementTestShrinkFreeListBailoutAvoidFragmentationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTestResizeBailsOutDuringGCTest {
    pub base: ExplicitManagementTest,
}

impl ExplicitManagementTestResizeBailsOutDuringGCTest {
    pub unsafe fn test_body(this: *mut Self) {
        let o = make_garbage_collected_with_additional_bytes::<DynamicallySized>(
            heap::Heap::get_allocation_handle(TestWithHeap::get_heap(&raw const (*this).base.base)),
            AdditionalBytes::new((ObjectAllocator::SMALLEST_SPACE_SIZE - 1) as u32),
        );
        let heap = BasePage::heap(BasePage::from_payload(o as *mut rt::c_void));
        HeapBase::set_in_atomic_pause_for_testing(heap, true);
        let allocated_size_before =
            ExplicitManagementTest::allocated_object_size(this as *const ExplicitManagementTest);
        // Grow:
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(resize::<DynamicallySized>(
                        o,
                        AdditionalBytes::new(ObjectAllocator::SMALLEST_SPACE_SIZE as u32)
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
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        208,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::Resize(*o, AdditionalBytes(ObjectAllocator::kSmallestSpaceSize))".as_ptr(),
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
        // Shrink:
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(resize::<DynamicallySized>(
                        o,
                        AdditionalBytes::new(0)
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
                            __data: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        210,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::Resize(*o, AdditionalBytes(0))".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"allocated_size_before".as_ptr(),
                c"AllocatedObjectSize()".as_ptr(),
                &raw const allocated_size_before,
                &ExplicitManagementTest::allocated_object_size(this as *const ExplicitManagementTest),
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
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        HeapBase::set_in_atomic_pause_for_testing(heap, false);
    }
}

pub static EXPLICIT_MANAGEMENT_TEST_RESIZE_BAILS_OUT_DURING_GC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_explicit_management_test_resize_bails_out_during_gc_test_test_info() {
    *EXPLICIT_MANAGEMENT_TEST_RESIZE_BAILS_OUT_DURING_GC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrExplicitManagementTestResizeBailsOutDuringGCTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ExplicitManagementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ResizeBailsOutDuringGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    199,
                );
                t_2.live()
            },
            get_type_id_explicit_management_test(),
            SuiteApiResolver::<ExplicitManagementTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                199,
            ),
            SuiteApiResolver::<ExplicitManagementTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                199,
            ),
            UniquePtrExplicitManagementTestResizeBailsOutDuringGCTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ExplicitManagementTestResizeBailsOutDuringGCTest>>(TestFactoryImplVtable::<ExplicitManagementTestResizeBailsOutDuringGCTest>::new_explicit_management_test_resize_bails_out_during_gc_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ExplicitManagementTestResizeBailsOutDuringGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ExplicitManagementTest::construct(this as *mut ExplicitManagementTest);
        *(this as *mut *const rt::Table) =
            &raw const EXPLICIT_MANAGEMENT_TEST_RESIZE_BAILS_OUT_DURING_GC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExplicitManagementTest::destroy(this as *mut ExplicitManagementTest); }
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
    type_info: std::ptr::null(),
    slots: ExplicitManagementTestResizeBailsOutDuringGCTestVtable {
        destroy: ExplicitManagementTestResizeBailsOutDuringGCTest::destroy,
        delete: |p0| unsafe {
            ExplicitManagementTestResizeBailsOutDuringGCTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ExplicitManagementTest::tear_down(p0 as *mut ExplicitManagementTest) },
        test_body: ExplicitManagementTestResizeBailsOutDuringGCTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
