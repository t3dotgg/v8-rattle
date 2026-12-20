// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/allocation-unittest.cc

use crate::include::cppgc::heap;
use crate::include::cppgc::allocation::{
    CanContainMixins, MakeGarbageCollectedTraitInternalAllocationDispatcher,
    MakeGarbageCollectedTraitInternalAllocationDispatcherVoid, make_garbage_collected_3,
    make_garbage_collected_allocation_handle, make_garbage_collected_allocation_handle_2,
    make_garbage_collected_allocation_handle_3, make_garbage_collected_allocation_handle_5,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::custom_space::{CustomSpace, CustomSpaceIndex};
use crate::include::cppgc::explicit_management::free_unreferenced_object;
use crate::include::cppgc::heap::{HeapMarkingType, HeapOptions, HeapSweepingType};
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::member::BasicMemberMovableSampledGCed;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::platform::{AllocationSampler, Platform};
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{count, find_ptr___wrap_iter_2, find_void};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    UniquePtrCppgcAllocationTestAlignToDoubleWordFromAlignedTest,
    UniquePtrCppgcAllocationTestAlignToDoubleWordFromUnalignedTest,
    UniquePtrCppgcAllocationTestAllocationSamplerCompactionTest,
    UniquePtrCppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest,
    UniquePtrCppgcAllocationTestAllocationSamplerTest,
    UniquePtrCppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest,
    UniquePtrCppgcAllocationTestDoubleWordAlignedAllocationTest,
    UniquePtrCppgcAllocationTestLargeDoubleWordAlignedAllocationTest,
    UniquePtrCppgcAllocationTestLargePagesAreZeroedOutTest,
    UniquePtrCppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest,
    UniquePtrCppgcAllocationTestReuseMemoryFromFreelistTest, UniquePtrHeap, UniquePtrMarkerBase, allocator,
    make_shared_2, make_unique, shared_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorCustomSpaceBase, VectorTestAllocationSamplerAllocation, VectorVoidPtrAllocator_2};
use crate::samples::cppgc::hello_world::Destroy;
use crate::src::execution::microtask_queue;
use crate::src::heap::cppgc_internal::compactor::Compactor;
use crate::src::heap::cppgc_internal::globals::{AccessMode, LARGE_OBJECT_SIZE_THRESHOLD};
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{
    CollectionType, FreeMemoryHandling, GCConfig, IsForcedGC, SweepingConfig,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::NormalPage;
use crate::src::heap::cppgc_internal::marker::MarkerBase;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    make_garbage_collected_callback_in_ctor, make_garbage_collected_movable_sampled_g_ced,
};
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_449_VALUE, SOURCE_LOCATION_IMPL_460_VALUE, SOURCE_LOCATION_IMPL_606_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_usize_u32, cmp_helper_ne_large_sampled_object, cmp_helper_ne_void_mutrtcvoid, cmp_helper_ne_void_void,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_cppgc_allocation_test;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_3,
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
pub struct CppgcAllocationTest {
    pub base: TestWithHeap,
}

impl CppgcAllocationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const CPPGC_ALLOCATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTest),
    pub delete: unsafe fn(*mut CppgcAllocationTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTest),
    pub setup: unsafe fn(*mut CppgcAllocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_VTABLE: rt::Const<(rt::VTable<CppgcAllocationTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CppgcAllocationTestVtable {
            destroy: CppgcAllocationTest::destroy,
            delete: |p0| unsafe {
                CppgcAllocationTest::destroy(p0);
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
pub struct GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAllocatedArray {
    pub array: [i8; HeapAllocatedArray::ARRAY_SIZE as usize],
}

impl HeapAllocatedArray {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        for i in 0..Self::ARRAY_SIZE {
            *(&raw mut (*this).array as *mut i8).offset(i as isize) = (i % 128) as i8;
        }
    }

    #[inline]
    pub unsafe fn at(this: *mut Self, i: usize) -> i8 { *(&raw mut (*this).array as *mut i8).add(i) }

    pub const ARRAY_SIZE: i32 = 1000;
}

impl microtask_queue::Construct for HeapAllocatedArray {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { HeapAllocatedArray::construct(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest {
    pub base: CppgcAllocationTest,
}

impl CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Allocate an object in the heap.
        let array = make_garbage_collected_allocation_handle_2::<HeapAllocatedArray, { CanContainMixins::No as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        // Sanity check of the contents in the heap.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"array->at(0)".as_ptr(),
                &0,
                &HeapAllocatedArray::at(array, 0),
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i32(
                &raw mut gtest_ar,
                c"42".as_ptr(),
                c"array->at(42)".as_ptr(),
                &42,
                &HeapAllocatedArray::at(array, 42),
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"array->at(128)".as_ptr(),
                &0,
                &HeapAllocatedArray::at(array, 128),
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i32(
                &raw mut gtest_ar,
                c"999 % 128".as_ptr(),
                c"array->at(999)".as_ptr(),
                &(999 % 128),
                &HeapAllocatedArray::at(array, 999),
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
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
        rt::temp!(t_4, UniquePtrCppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MakeGarbageCollectedPreservesPayload".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    52,
                );
                t_2.live()
            },
            get_type_id_cppgc_allocation_test(),
            SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                52,
            ),
            UniquePtrCppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest>,
                >(TestFactoryImplVtable::<
                    CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest,
                >::new_cppgc_allocation_test_make_garbage_collected_preserves_payload_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CppgcAllocationTest::construct(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CPPGC_ALLOCATION_TEST_MAKE_GARBAGE_COLLECTED_PRESERVES_PAYLOAD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CppgcAllocationTest::destroy(this as *mut CppgcAllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest),
    pub setup: unsafe fn(
        *mut CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_MAKE_GARBAGE_COLLECTED_PRESERVES_PAYLOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTestVtable {
        destroy: CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest::destroy,
        delete: |p0| unsafe {
            CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestReuseMemoryFromFreelistTest {
    pub base: CppgcAllocationTest,
}

impl CppgcAllocationTestReuseMemoryFromFreelistTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Allocate 3 objects so that the address we look for below is not at the
        // start of the page.
        make_garbage_collected_allocation_handle_3::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        make_garbage_collected_allocation_handle_3::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let p1 = make_garbage_collected_allocation_handle_3::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        // GC reclaims all objects. LABs are reset during the GC. Use a GC that does
        // not release memory back to the OS to ensure that memory is reused.
        Heap::collect_garbage(
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)),
            GCConfig {
                collection_type: CollectionType::Major,
                stack_state: EmbedderStackState::NoHeapPointers,
                marking_type: HeapMarkingType::Atomic,
                sweeping_type: HeapSweepingType::Atomic,
                free_memory_handling: FreeMemoryHandling::RetainMemory,
                is_forced_gc: IsForcedGC::Forced,
            },
        );
        // Now the freed memory in the first GC should be reused. Allocating 3
        // objects again should suffice but allocating 5 to give the test some slack.
        let mut reused_memory_found = false;
        for _ in 0..5i32 {
            let p2 = make_garbage_collected_allocation_handle_3::<
                GCed,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                0,
            >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
            if p1 == p2 {
                reused_memory_found = true;
                break;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(reused_memory_found),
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
                            __data: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        87,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reused_memory_found".as_ptr(),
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

pub static CPPGC_ALLOCATION_TEST_REUSE_MEMORY_FROM_FREELIST_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_cppgc_allocation_test_reuse_memory_from_freelist_test_test_info() {
    *CPPGC_ALLOCATION_TEST_REUSE_MEMORY_FROM_FREELIST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCppgcAllocationTestReuseMemoryFromFreelistTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReuseMemoryFromFreelist".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    64,
                );
                t_2.live()
            },
            get_type_id_cppgc_allocation_test(),
            SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                64,
            ),
            UniquePtrCppgcAllocationTestReuseMemoryFromFreelistTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CppgcAllocationTestReuseMemoryFromFreelistTest>>(TestFactoryImplVtable::<CppgcAllocationTestReuseMemoryFromFreelistTest>::new_cppgc_allocation_test_reuse_memory_from_freelist_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppgcAllocationTestReuseMemoryFromFreelistTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CppgcAllocationTest::construct(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CPPGC_ALLOCATION_TEST_REUSE_MEMORY_FROM_FREELIST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CppgcAllocationTest::destroy(this as *mut CppgcAllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestReuseMemoryFromFreelistTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestReuseMemoryFromFreelistTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestReuseMemoryFromFreelistTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestReuseMemoryFromFreelistTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestReuseMemoryFromFreelistTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestReuseMemoryFromFreelistTest),
    pub setup: unsafe fn(*mut CppgcAllocationTestReuseMemoryFromFreelistTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_REUSE_MEMORY_FROM_FREELIST_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestReuseMemoryFromFreelistTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTestReuseMemoryFromFreelistTestVtable {
        destroy: CppgcAllocationTestReuseMemoryFromFreelistTest::destroy,
        delete: |p0| unsafe {
            CppgcAllocationTestReuseMemoryFromFreelistTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CppgcAllocationTestReuseMemoryFromFreelistTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallbackInCtor {
    pub _empty: u8,
}

impl CallbackInCtor {
    #[inline]
    pub unsafe fn new(
        callback: CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestTestBodyClosure,
    ) -> Self {
        let this = Self { _empty: 0 };
        CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestTestBodyClosure::call(
            &raw const callback,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest {
    pub base: CppgcAllocationTest,
}

impl CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let obj = make_garbage_collected_callback_in_ctor(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &mut CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestTestBodyClosure {
                this_: this,
            },
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_free::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        obj as *mut rt::c_void
                    ))),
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
                            __data: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(obj).IsFree()".as_ptr(),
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

pub static CPPGC_ALLOCATION_TEST_CONSERVATIVE_GC_DURING_ALLOCATION_DOES_NOT_RECLAIM_OBJECT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_cppgc_allocation_test_conservative_gc_during_allocation_does_not_reclaim_object_test_test_info() {
    *CPPGC_ALLOCATION_TEST_CONSERVATIVE_GC_DURING_ALLOCATION_DOES_NOT_RECLAIM_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConservativeGCDuringAllocationDoesNotReclaimObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    103,
                );
                t_2.live()
            },
            get_type_id_cppgc_allocation_test(),
            SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                103,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                103,
            ),
            UniquePtrCppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest,
                        >::new_cppgc_allocation_test_conservative_gc_during_allocation_does_not_reclaim_object_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestTestBodyClosure {
    pub this_: *mut CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest,
}

impl CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { TestWithHeap::conservative_gc(&raw mut (*(*this).this_).base.base); }
}

impl CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CppgcAllocationTest::construct(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CPPGC_ALLOCATION_TEST_CONSERVATIVE_GC_DURING_ALLOCATION_DOES_NOT_RECLAIM_OBJECT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CppgcAllocationTest::destroy(this as *mut CppgcAllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest),
    pub setup: unsafe fn(
        *mut CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_CONSERVATIVE_GC_DURING_ALLOCATION_DOES_NOT_RECLAIM_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestVtable {
        destroy: CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest::destroy,
        delete: |p0| unsafe {
            CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// The test below requires that a large object is reused in the GC. This only
// reliably works on 64-bit builds using caged heap. On 32-bit builds large
// objects are mapped in individually and returned to the OS as a whole on
// reclamation.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObjectCheckingPayloadForZeroMemory {
    pub data: [i8; LargeObjectCheckingPayloadForZeroMemory::DATA_SIZE],
}

impl LargeObjectCheckingPayloadForZeroMemory {
    pub const DATA_SIZE: usize = LARGE_OBJECT_SIZE_THRESHOLD + 1;

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        for i in 0..Self::DATA_SIZE {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i8>(
                    &raw mut gtest_ar,
                    c"0".as_ptr(),
                    c"data[i]".as_ptr(),
                    &0,
                    (&raw mut (*this).data as *mut i8).add(i),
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
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            124,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { *DESTRUCTOR_CALLS.p() = (*DESTRUCTOR_CALLS.p()).wrapping_add(1); }
}

impl microtask_queue::Construct for LargeObjectCheckingPayloadForZeroMemory {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { LargeObjectCheckingPayloadForZeroMemory::construct(this) }
}

impl Destroy for LargeObjectCheckingPayloadForZeroMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LargeObjectCheckingPayloadForZeroMemory::destroy(this) }
}

pub static DESTRUCTOR_CALLS: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestLargePagesAreZeroedOutTest {
    pub base: CppgcAllocationTest,
}

impl CppgcAllocationTestLargePagesAreZeroedOutTest {
    pub unsafe fn test_body(this: *mut Self) {
        *DESTRUCTOR_CALLS.p() = 0;
        let initial_object = make_garbage_collected_allocation_handle_2::<
            LargeObjectCheckingPayloadForZeroMemory,
            { CanContainMixins::No as i32 },
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        rt::memset_inline(
            &raw mut (*initial_object).data as *mut rt::c_void,
            0xffi32,
            LargeObjectCheckingPayloadForZeroMemory::DATA_SIZE,
        );
        // GC ignores stack and thus frees the object.
        TestWithHeap::precise_gc(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"LargeObjectCheckingPayloadForZeroMemory::destructor_calls".as_ptr(),
                &1,
                DESTRUCTOR_CALLS.p(),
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let new_object = make_garbage_collected_allocation_handle_2::<
            LargeObjectCheckingPayloadForZeroMemory,
            { CanContainMixins::No as i32 },
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        // If the following check fails, then the GC didn't reuse the underlying page
        // and the test doesn't check anything.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<
                *mut LargeObjectCheckingPayloadForZeroMemory,
                *mut LargeObjectCheckingPayloadForZeroMemory,
            >(
                &raw mut gtest_ar,
                c"initial_object".as_ptr(),
                c"new_object".as_ptr(),
                &raw const initial_object,
                &raw const new_object,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        150,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CPPGC_ALLOCATION_TEST_LARGE_PAGES_ARE_ZEROED_OUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_cppgc_allocation_test_large_pages_are_zeroed_out_test_test_info() {
    *CPPGC_ALLOCATION_TEST_LARGE_PAGES_ARE_ZEROED_OUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCppgcAllocationTestLargePagesAreZeroedOutTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LargePagesAreZeroedOut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    135,
                );
                t_2.live()
            },
            get_type_id_cppgc_allocation_test(),
            SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                135,
            ),
            UniquePtrCppgcAllocationTestLargePagesAreZeroedOutTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CppgcAllocationTestLargePagesAreZeroedOutTest>>(TestFactoryImplVtable::<CppgcAllocationTestLargePagesAreZeroedOutTest>::new_cppgc_allocation_test_large_pages_are_zeroed_out_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppgcAllocationTestLargePagesAreZeroedOutTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CppgcAllocationTest::construct(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CPPGC_ALLOCATION_TEST_LARGE_PAGES_ARE_ZEROED_OUT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CppgcAllocationTest::destroy(this as *mut CppgcAllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestLargePagesAreZeroedOutTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestLargePagesAreZeroedOutTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestLargePagesAreZeroedOutTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestLargePagesAreZeroedOutTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestLargePagesAreZeroedOutTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestLargePagesAreZeroedOutTest),
    pub setup: unsafe fn(*mut CppgcAllocationTestLargePagesAreZeroedOutTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_LARGE_PAGES_ARE_ZEROED_OUT_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestLargePagesAreZeroedOutTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTestLargePagesAreZeroedOutTestVtable {
        destroy: CppgcAllocationTestLargePagesAreZeroedOutTest::destroy,
        delete: |p0| unsafe {
            CppgcAllocationTestLargePagesAreZeroedOutTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CppgcAllocationTestLargePagesAreZeroedOutTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub const DOUBLE_WORD: usize = 2 * size_of::<*mut rt::c_void>();

pub const WORD: usize = size_of::<*mut rt::c_void>();

pub static WORD_STATIC: rt::Const<usize> = rt::Const::new(WORD);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct DoubleWordAligned {
    pub _empty: [u8; 16],
}

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct LargeDoubleWordAligned {
    pub vptr: *const rt::Table,
    pub array: [i8; LARGE_OBJECT_SIZE_THRESHOLD],
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self);
}

impl LargeDoubleWordAligned {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = &raw const LARGE_DOUBLE_WORD_ALIGNED_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Construct for LargeDoubleWordAligned {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { LargeDoubleWordAligned::construct(this) }
}

impl LargeDoubleWordAligned {
    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeDoubleWordAlignedVtable {
    pub trace: unsafe fn(*const LargeDoubleWordAligned, *mut Visitor),
}

pub static LARGE_DOUBLE_WORD_ALIGNED_VTABLE: rt::Const<(rt::VTable<LargeDoubleWordAlignedVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LargeDoubleWordAlignedVtable { trace: LargeDoubleWordAligned::trace },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPadding {
    /// Gets allocated in using RegularSpaceType::Normal4.
    pub base_size: [i8; 128],
    pub padding: [i8; 16],
}

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct AlignedCustomPadding {
    /// Gets allocated in using RegularSpaceType::Normal4.
    pub base_size: [i8; 128],
    pub padding: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestDoubleWordAlignedAllocationTest {
    pub base: CppgcAllocationTest,
}

impl CppgcAllocationTestDoubleWordAlignedAllocationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gced = make_garbage_collected_allocation_handle_3::<
            DoubleWordAligned,
            MakeGarbageCollectedTraitInternalAllocationDispatcherVoid<DoubleWordAligned>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"reinterpret_cast<uintptr_t>(gced) & kAlignmentMask".as_ptr(),
                &0,
                &(gced as usize & ALIGNMENT_MASK),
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CPPGC_ALLOCATION_TEST_DOUBLE_WORD_ALIGNED_ALLOCATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_cppgc_allocation_test_double_word_aligned_allocation_test_test_info() {
    *CPPGC_ALLOCATION_TEST_DOUBLE_WORD_ALIGNED_ALLOCATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCppgcAllocationTestDoubleWordAlignedAllocationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DoubleWordAlignedAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    192,
                );
                t_2.live()
            },
            get_type_id_cppgc_allocation_test(),
            SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                192,
            ),
            UniquePtrCppgcAllocationTestDoubleWordAlignedAllocationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CppgcAllocationTestDoubleWordAlignedAllocationTest>>(TestFactoryImplVtable::<CppgcAllocationTestDoubleWordAlignedAllocationTest>::new_cppgc_allocation_test_double_word_aligned_allocation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const ALIGNMENT_MASK: usize = DOUBLE_WORD - 1;

impl CppgcAllocationTestDoubleWordAlignedAllocationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CppgcAllocationTest::construct(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CPPGC_ALLOCATION_TEST_DOUBLE_WORD_ALIGNED_ALLOCATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CppgcAllocationTest::destroy(this as *mut CppgcAllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestDoubleWordAlignedAllocationTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestDoubleWordAlignedAllocationTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestDoubleWordAlignedAllocationTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestDoubleWordAlignedAllocationTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestDoubleWordAlignedAllocationTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestDoubleWordAlignedAllocationTest),
    pub setup: unsafe fn(*mut CppgcAllocationTestDoubleWordAlignedAllocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_DOUBLE_WORD_ALIGNED_ALLOCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestDoubleWordAlignedAllocationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTestDoubleWordAlignedAllocationTestVtable {
        destroy: CppgcAllocationTestDoubleWordAlignedAllocationTest::destroy,
        delete: |p0| unsafe {
            CppgcAllocationTestDoubleWordAlignedAllocationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CppgcAllocationTestDoubleWordAlignedAllocationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestLargeDoubleWordAlignedAllocationTest {
    pub base: CppgcAllocationTest,
}

impl CppgcAllocationTestLargeDoubleWordAlignedAllocationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gced = make_garbage_collected_allocation_handle_5::<
            LargeDoubleWordAligned,
            MakeGarbageCollectedTraitInternalAllocationDispatcherVoid<LargeDoubleWordAligned>,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"reinterpret_cast<uintptr_t>(gced) & kAlignmentMask".as_ptr(),
                &0,
                &(gced as usize & TEST_BODY_ALIGNMENT_MASK),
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CPPGC_ALLOCATION_TEST_LARGE_DOUBLE_WORD_ALIGNED_ALLOCATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_cppgc_allocation_test_large_double_word_aligned_allocation_test_test_info() {
    *CPPGC_ALLOCATION_TEST_LARGE_DOUBLE_WORD_ALIGNED_ALLOCATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCppgcAllocationTestLargeDoubleWordAlignedAllocationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LargeDoubleWordAlignedAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    198,
                );
                t_2.live()
            },
            get_type_id_cppgc_allocation_test(),
            SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                198,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                198,
            ),
            UniquePtrCppgcAllocationTestLargeDoubleWordAlignedAllocationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CppgcAllocationTestLargeDoubleWordAlignedAllocationTest>>(TestFactoryImplVtable::<CppgcAllocationTestLargeDoubleWordAlignedAllocationTest>::new_cppgc_allocation_test_large_double_word_aligned_allocation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const TEST_BODY_ALIGNMENT_MASK: usize = DOUBLE_WORD - 1;

impl CppgcAllocationTestLargeDoubleWordAlignedAllocationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CppgcAllocationTest::construct(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CPPGC_ALLOCATION_TEST_LARGE_DOUBLE_WORD_ALIGNED_ALLOCATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CppgcAllocationTest::destroy(this as *mut CppgcAllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestLargeDoubleWordAlignedAllocationTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestLargeDoubleWordAlignedAllocationTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestLargeDoubleWordAlignedAllocationTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestLargeDoubleWordAlignedAllocationTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestLargeDoubleWordAlignedAllocationTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestLargeDoubleWordAlignedAllocationTest),
    pub setup:
        unsafe fn(*mut CppgcAllocationTestLargeDoubleWordAlignedAllocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_LARGE_DOUBLE_WORD_ALIGNED_ALLOCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestLargeDoubleWordAlignedAllocationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTestLargeDoubleWordAlignedAllocationTestVtable {
        destroy: CppgcAllocationTestLargeDoubleWordAlignedAllocationTest::destroy,
        delete: |p0| unsafe {
            CppgcAllocationTestLargeDoubleWordAlignedAllocationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CppgcAllocationTestLargeDoubleWordAlignedAllocationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestAlignToDoubleWordFromUnalignedTest {
    pub base: CppgcAllocationTest,
}

impl CppgcAllocationTestAlignToDoubleWordFromUnalignedTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The address from which the next object can be allocated, i.e. the end of
        // |padding_object|, should not be double-word aligned. Allocate extra objects
        // to ensure padding in case payload start is 16-byte aligned.
        const { assert!((size_of::<HeapObjectHeader>() + size_of::<CustomPadding>()) % DOUBLE_WORD == WORD) };
        let mut padding_object: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        if NormalPage::payload_size() % DOUBLE_WORD == 0 {
            padding_object = make_garbage_collected_allocation_handle::<
                CustomPadding,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<CustomPadding, { CanContainMixins::No as i32 }>,
                0,
            >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base))
                as *mut rt::c_void;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"kWord".as_ptr(),
                    c"(reinterpret_cast<uintptr_t>(padding_object) + sizeof(PaddingObject)) & kAlignmentMask".as_ptr(),
                    WORD_STATIC.p(),
                    &((padding_object as usize).wrapping_add(size_of::<CustomPadding>())
                        & CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_UNALIGNED_TEST_TEST_BODY_ALIGNMENT_MASK),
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
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            219,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
        }
        let aligned_object = make_garbage_collected_allocation_handle::<
            AlignedCustomPadding,
            MakeGarbageCollectedTraitInternalAllocationDispatcherVoid<AlignedCustomPadding>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"reinterpret_cast<uintptr_t>(aligned_object) & kAlignmentMask".as_ptr(),
                &0,
                &(aligned_object as usize
                    & CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_UNALIGNED_TEST_TEST_BODY_ALIGNMENT_MASK),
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        224,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        if !padding_object.is_null() {
            // Test only yielded a reliable result if objects are adjacent to each
            // other.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"reinterpret_cast<uintptr_t>(padding_object) + sizeof(PaddingObject) + sizeof(HeapObjectHeader)"
                        .as_ptr(),
                    c"reinterpret_cast<uintptr_t>(aligned_object)".as_ptr(),
                    &(padding_object as usize)
                        .wrapping_add(size_of::<CustomPadding>())
                        .wrapping_add(size_of::<HeapObjectHeader>()),
                    &(aligned_object as usize),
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
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            230,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
        }
    }
}

pub static CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_UNALIGNED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_cppgc_allocation_test_align_to_double_word_from_unaligned_test_test_info() {
    *CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_UNALIGNED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCppgcAllocationTestAlignToDoubleWordFromUnalignedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AlignToDoubleWordFromUnaligned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            get_type_id_cppgc_allocation_test(),
            SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                205,
            ),
            UniquePtrCppgcAllocationTestAlignToDoubleWordFromUnalignedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CppgcAllocationTestAlignToDoubleWordFromUnalignedTest>>(TestFactoryImplVtable::<CppgcAllocationTestAlignToDoubleWordFromUnalignedTest>::new_cppgc_allocation_test_align_to_double_word_from_unaligned_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_UNALIGNED_TEST_TEST_BODY_ALIGNMENT_MASK: usize =
    DOUBLE_WORD - 1;

impl CppgcAllocationTestAlignToDoubleWordFromUnalignedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CppgcAllocationTest::construct(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_UNALIGNED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CppgcAllocationTest::destroy(this as *mut CppgcAllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestAlignToDoubleWordFromUnalignedTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromUnalignedTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromUnalignedTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromUnalignedTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromUnalignedTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromUnalignedTest),
    pub setup:
        unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromUnalignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_UNALIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestAlignToDoubleWordFromUnalignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTestAlignToDoubleWordFromUnalignedTestVtable {
        destroy: CppgcAllocationTestAlignToDoubleWordFromUnalignedTest::destroy,
        delete: |p0| unsafe {
            CppgcAllocationTestAlignToDoubleWordFromUnalignedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CppgcAllocationTestAlignToDoubleWordFromUnalignedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestAlignToDoubleWordFromAlignedTest {
    pub base: CppgcAllocationTest,
}

impl CppgcAllocationTestAlignToDoubleWordFromAlignedTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The address from which the next object can be allocated, i.e. the end of
        // |padding_object|, should be double-word aligned. Allocate extra objects to
        // ensure padding in case payload start is 8-byte aligned.
        const { assert!((size_of::<HeapObjectHeader>() + size_of::<CustomPadding>()) % DOUBLE_WORD == WORD) };
        let mut padding_object: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        if NormalPage::payload_size() % DOUBLE_WORD == WORD {
            padding_object = make_garbage_collected_allocation_handle::<
                CustomPadding,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<CustomPadding, { CanContainMixins::No as i32 }>,
                0,
            >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base))
                as *mut rt::c_void;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"(reinterpret_cast<uintptr_t>(padding_object) + sizeof(PaddingObject)) & kAlignmentMask".as_ptr(),
                    &0,
                    &((padding_object as usize).wrapping_add(size_of::<CustomPadding>())
                        & CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_ALIGNED_TEST_TEST_BODY_ALIGNMENT_MASK),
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
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            248,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
        }
        let aligned_object = make_garbage_collected_allocation_handle::<
            AlignedCustomPadding,
            MakeGarbageCollectedTraitInternalAllocationDispatcherVoid<AlignedCustomPadding>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"reinterpret_cast<uintptr_t>(aligned_object) & kAlignmentMask".as_ptr(),
                &0,
                &(aligned_object as usize
                    & CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_ALIGNED_TEST_TEST_BODY_ALIGNMENT_MASK),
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        253,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        if !padding_object.is_null() {
            // Test only yielded a reliable result if objects are adjacent to each
            // other.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"reinterpret_cast<uintptr_t>(padding_object) + sizeof(PaddingObject) + 2 * sizeof(HeapObjectHeader)".as_ptr(), c"reinterpret_cast<uintptr_t>(aligned_object)".as_ptr(), &(padding_object as usize).wrapping_add(size_of::<CustomPadding>()).wrapping_add(2 * size_of::<HeapObjectHeader>()), &(aligned_object as usize));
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
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            259,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
        }
    }
}

pub static CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_ALIGNED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_cppgc_allocation_test_align_to_double_word_from_aligned_test_test_info() {
    *CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_ALIGNED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCppgcAllocationTestAlignToDoubleWordFromAlignedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AlignToDoubleWordFromAligned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_cppgc_allocation_test(),
            SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrCppgcAllocationTestAlignToDoubleWordFromAlignedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CppgcAllocationTestAlignToDoubleWordFromAlignedTest>>(TestFactoryImplVtable::<CppgcAllocationTestAlignToDoubleWordFromAlignedTest>::new_cppgc_allocation_test_align_to_double_word_from_aligned_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_ALIGNED_TEST_TEST_BODY_ALIGNMENT_MASK: usize =
    DOUBLE_WORD - 1;

impl CppgcAllocationTestAlignToDoubleWordFromAlignedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CppgcAllocationTest::construct(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_ALIGNED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CppgcAllocationTest::destroy(this as *mut CppgcAllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestAlignToDoubleWordFromAlignedTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromAlignedTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromAlignedTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromAlignedTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromAlignedTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromAlignedTest),
    pub setup:
        unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromAlignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_ALIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestAlignToDoubleWordFromAlignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTestAlignToDoubleWordFromAlignedTestVtable {
        destroy: CppgcAllocationTestAlignToDoubleWordFromAlignedTest::destroy,
        delete: |p0| unsafe {
            CppgcAllocationTestAlignToDoubleWordFromAlignedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CppgcAllocationTestAlignToDoubleWordFromAlignedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocationSampler {
    pub base: AllocationSampler,
    pub sample_interval: usize,
    pub allocations: VectorTestAllocationSamplerAllocation,
    pub freed: VectorVoidPtrAllocator_2,
}

impl TestAllocationSampler {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: AllocationSampler::new(),
            sample_interval: 0,
            allocations: VectorTestAllocationSamplerAllocation::new(),
            freed: VectorVoidPtrAllocator_2::new(),
        };
        this.base.vptr = &raw const TEST_ALLOCATION_SAMPLER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TEST_ALLOCATION_SAMPLER_VTABLE.0.0.slots as *const rt::Table;
        VectorVoidPtrAllocator_2::destroy(&raw mut (*this).freed);
        VectorTestAllocationSamplerAllocation::destroy(&raw mut (*this).allocations);
        AllocationSampler::destroy(this as *mut AllocationSampler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocationSamplerAllocation {
    pub address: *mut rt::c_void,
    pub size: usize,
}

impl TestAllocationSampler {
    #[inline]
    pub unsafe fn get_sample_interval(this: *const Self) -> usize { (*this).sample_interval }

    #[inline]
    pub unsafe fn on_allocated(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        VectorTestAllocationSamplerAllocation::push_back_move_move(
            &raw mut (*this).allocations,
            TestAllocationSamplerAllocation { address, size },
        );
        true
    }

    #[inline]
    pub unsafe fn on_freed(this: *mut Self, address: *mut rt::c_void) {
        VectorVoidPtrAllocator_2::push_back(&raw mut (*this).freed, address);
    }

    #[inline]
    pub unsafe fn on_move(this: *mut Self, from: *mut rt::c_void, to: *mut rt::c_void, size: usize) -> bool {
        Self::on_freed(this, from);
        Self::on_allocated(this, to, size)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocationSamplerVtable {
    pub destroy: unsafe fn(*mut TestAllocationSampler),
    pub delete: unsafe fn(*mut TestAllocationSampler),
    pub get_sample_interval: unsafe fn(*const TestAllocationSampler) -> usize,
    pub on_allocated: unsafe fn(*mut TestAllocationSampler, *mut rt::c_void, usize) -> bool,
    pub on_freed: unsafe fn(*mut TestAllocationSampler, *mut rt::c_void),
    pub on_move: unsafe fn(*mut TestAllocationSampler, *mut rt::c_void, *mut rt::c_void, usize) -> bool,
}

impl rt::Destroy for TestAllocationSampler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestAllocationSampler) { TestAllocationSampler::destroy(this) }
}

pub static TEST_ALLOCATION_SAMPLER_VTABLE: rt::Const<(rt::VTable<TestAllocationSamplerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestAllocationSamplerVtable {
            destroy: TestAllocationSampler::destroy,
            delete: |p0| unsafe {
                TestAllocationSampler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_sample_interval: TestAllocationSampler::get_sample_interval,
            on_allocated: TestAllocationSampler::on_allocated,
            on_freed: TestAllocationSampler::on_freed,
            on_move: TestAllocationSampler::on_move,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SampledObject {
    pub data: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeSampledObject {
    pub data: [i8; LARGE_OBJECT_SIZE_THRESHOLD + 1024],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestAllocationSamplerTest {
    pub base: CppgcAllocationTest,
}

impl CppgcAllocationTestAllocationSamplerTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(TestAllocationSampler, sampler = TestAllocationSampler::new());
        sampler.sample_interval = 1024; // Clamp LAB to 1KB.
        rt::scoped!(shared_ptr<TestPlatform>, platform = make_shared_2::<TestPlatform>());
        rt::scoped!(HeapOptions, options = HeapOptions::new());
        options.allocation_sampler = &raw mut sampler as *mut AllocationSampler;
        rt::scoped!(
            UniquePtrHeap,
            heap = heap::Heap::create(
                <shared_ptr<Platform>>::from_shared_ptr_test_platform(platform),
                &mut rt::scoped(HeapOptions::new_move(&raw mut options)).0
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"sampler.allocations.size()".as_ptr(),
                &0,
                &VectorTestAllocationSamplerAllocation::size(&raw const sampler.allocations),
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        307,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Allocate an object in regular space, which triggers a clamped LAB refill
        // and samples the object crossing the LAB boundary.
        let obj1 = make_garbage_collected_allocation_handle::<
            SampledObject,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<SampledObject, { CanContainMixins::No as i32 }>,
            0,
        >(heap::Heap::get_allocation_handle(heap.arrow()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_3::<SampledObject>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"obj1".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const obj1,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        312,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_usize_u32(
                &raw mut gtest_ar,
                c"sampler.allocations.size()".as_ptr(),
                c"1u".as_ptr(),
                &VectorTestAllocationSamplerAllocation::size(&raw const sampler.allocations),
                &1,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        313,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_void::<SampledObject>(
                &raw mut gtest_ar,
                c"obj1".as_ptr(),
                c"sampler.allocations[0].address".as_ptr(),
                &raw const obj1,
                &raw const (*VectorTestAllocationSamplerAllocation::index(&raw mut sampler.allocations, 0)).address,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        314,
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
                c"sizeof(SampledObject) + sizeof(HeapObjectHeader)".as_ptr(),
                c"sampler.allocations[0].size".as_ptr(),
                &(size_of::<SampledObject>() + size_of::<HeapObjectHeader>()),
                &raw const (*VectorTestAllocationSamplerAllocation::index(&raw mut sampler.allocations, 0)).size,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        316,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Allocate a large object (> LARGE_OBJECT_SIZE_THRESHOLD).
        let prev_allocations = VectorTestAllocationSamplerAllocation::size(&raw const sampler.allocations);
        let large_obj = make_garbage_collected_allocation_handle::<
            LargeSampledObject,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<LargeSampledObject, { CanContainMixins::No as i32 }>,
            0,
        >(heap::Heap::get_allocation_handle(heap.arrow()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_3::<LargeSampledObject>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"large_obj".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const large_obj,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        322,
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
                c"sampler.allocations.size()".as_ptr(),
                c"prev_allocations + 1".as_ptr(),
                &VectorTestAllocationSamplerAllocation::size(&raw const sampler.allocations),
                &prev_allocations.wrapping_add(1),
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        323,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_void::<LargeSampledObject>(
                &raw mut gtest_ar,
                c"large_obj".as_ptr(),
                c"sampler.allocations.back().address".as_ptr(),
                &raw const large_obj,
                &raw const (*VectorTestAllocationSamplerAllocation::back(&raw mut sampler.allocations)).address,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        324,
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
                c"sizeof(LargeSampledObject) + sizeof(HeapObjectHeader)".as_ptr(),
                c"sampler.allocations.back().size".as_ptr(),
                &(size_of::<LargeSampledObject>() + size_of::<HeapObjectHeader>()),
                &raw const (*VectorTestAllocationSamplerAllocation::back(&raw mut sampler.allocations)).size,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        326,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Allocate a large object that is kept alive through GC.
        rt::object!(
            surviving_obj =
                BasicPersistent::<LargeSampledObject, StrongPersistentPolicy>::construct_large_sampled_object(
                    make_garbage_collected_allocation_handle::<
                        LargeSampledObject,
                        MakeGarbageCollectedTraitInternalAllocationDispatcher<
                            LargeSampledObject,
                            { CanContainMixins::No as i32 },
                        >,
                        0,
                    >(heap::Heap::get_allocation_handle(heap.arrow())),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_606_VALUE.p() })
                )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_large_sampled_object(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"surviving_obj".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                surviving_obj,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        331,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_void::<LargeSampledObject>(
                &raw mut gtest_ar,
                c"surviving_obj.Get()".as_ptr(),
                c"sampler.allocations.back().address".as_ptr(),
                &BasicPersistent::<LargeSampledObject, StrongPersistentPolicy>::get(surviving_obj),
                &raw const (*VectorTestAllocationSamplerAllocation::back(&raw mut sampler.allocations)).address,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        332,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Trigger GC to verify unreachable objects notify on_freed, while reachable
        // objects remain alive.
        heap::Heap::force_garbage_collection_slow(
            heap.arrow(),
            c"Testing".as_ptr(),
            c"Testing".as_ptr(),
            EmbedderStackState::NoHeapPointers,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!eq_wrap_iter::<*mut rt::c_void>(
                        find_void::<SampledObject>(
                            VectorVoidPtrAllocator_2::begin(&raw mut sampler.freed),
                            VectorVoidPtrAllocator_2::end(&raw mut sampler.freed),
                            &raw const obj1
                        ),
                        VectorVoidPtrAllocator_2::end(&raw mut sampler.freed)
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
                            __data: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        339,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"std::find(sampler.freed.begin(), sampler.freed.end(), obj1) != sampler.freed.end()"
                                    .as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(!eq_wrap_iter::<*mut rt::c_void>(
                        find_void::<LargeSampledObject>(
                            VectorVoidPtrAllocator_2::begin(&raw mut sampler.freed),
                            VectorVoidPtrAllocator_2::end(&raw mut sampler.freed),
                            &raw const large_obj
                        ),
                        VectorVoidPtrAllocator_2::end(&raw mut sampler.freed)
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
                            __data: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        341,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"std::find(sampler.freed.begin(), sampler.freed.end(), large_obj) != sampler.freed.end()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                    assertion_result: AssertionResult::from_bool(eq_wrap_iter::<*mut rt::c_void>(
                        find_void::<LargeSampledObject>(
                            VectorVoidPtrAllocator_2::begin(&raw mut sampler.freed),
                            VectorVoidPtrAllocator_2::end(&raw mut sampler.freed),
                            &BasicPersistent::<LargeSampledObject, StrongPersistentPolicy>::get(surviving_obj)
                        ),
                        VectorVoidPtrAllocator_2::end(&raw mut sampler.freed)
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
                            __data: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        343,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"std::find(sampler.freed.begin(), sampler.freed.end(), surviving_obj.Get()) == sampler.freed.end()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Clear root and trigger second GC. The object should now be freed.
        let surviving_address =
            BasicPersistent::<LargeSampledObject, StrongPersistentPolicy>::get(surviving_obj) as *mut rt::c_void;
        BasicPersistent::<LargeSampledObject, StrongPersistentPolicy>::clear(surviving_obj);
        heap::Heap::force_garbage_collection_slow(
            heap.arrow(),
            c"Testing".as_ptr(),
            c"Testing".as_ptr(),
            EmbedderStackState::NoHeapPointers,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!eq_wrap_iter::<*mut rt::c_void>(
                        find_ptr___wrap_iter_2::<*mut *mut rt::c_void, *mut rt::c_void, *mut rt::c_void>(
                            VectorVoidPtrAllocator_2::begin(&raw mut sampler.freed),
                            VectorVoidPtrAllocator_2::end(&raw mut sampler.freed),
                            &raw const surviving_address
                        ),
                        VectorVoidPtrAllocator_2::end(&raw mut sampler.freed)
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
                            __data: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        351,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"std::find(sampler.freed.begin(), sampler.freed.end(), surviving_address) != sampler.freed.end()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Explicitly freeing a sampled object should immediately notify on_freed and
        // remove it from tracked objects.
        let explicitly_freed_obj = make_garbage_collected_allocation_handle::<
            LargeSampledObject,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<LargeSampledObject, { CanContainMixins::No as i32 }>,
            0,
        >(heap::Heap::get_allocation_handle(heap.arrow()));
        let explicitly_freed_address = explicitly_freed_obj as *mut rt::c_void;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_void_void_3(
                &raw mut gtest_ar,
                c"explicitly_freed_address".as_ptr(),
                c"sampler.allocations.back().address".as_ptr(),
                &raw const explicitly_freed_address,
                &raw const (*VectorTestAllocationSamplerAllocation::back(&raw mut sampler.allocations)).address,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        358,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        VectorVoidPtrAllocator_2::clear(&raw mut sampler.freed);
        free_unreferenced_object::<LargeSampledObject>(heap::Heap::get_heap_handle(heap.arrow()), explicitly_freed_obj);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"std::count(sampler.freed.begin(), sampler.freed.end(), explicitly_freed_address)".as_ptr(),
                &1,
                &count::<__wrap_iter<*mut *mut rt::c_void>, *const *mut rt::c_void>(
                    VectorVoidPtrAllocator_2::begin(&raw mut sampler.freed),
                    VectorVoidPtrAllocator_2::end(&raw mut sampler.freed),
                    &raw const explicitly_freed_address,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        VectorVoidPtrAllocator_2::clear(&raw mut sampler.freed);
        heap::Heap::force_garbage_collection_slow(
            heap.arrow(),
            c"Testing".as_ptr(),
            c"Testing".as_ptr(),
            EmbedderStackState::NoHeapPointers,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(VectorVoidPtrAllocator_2::empty(
                        &raw const sampler.freed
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
                            __data: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        366,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sampler.freed.empty()".as_ptr(),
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
        // Allocate an object that stays alive until heap destruction.
        rt::object!(
            teardown_obj =
                BasicPersistent::<LargeSampledObject, StrongPersistentPolicy>::construct_large_sampled_object(
                    make_garbage_collected_allocation_handle::<
                        LargeSampledObject,
                        MakeGarbageCollectedTraitInternalAllocationDispatcher<
                            LargeSampledObject,
                            { CanContainMixins::No as i32 },
                        >,
                        0,
                    >(heap::Heap::get_allocation_handle(heap.arrow())),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_449_VALUE.p() })
                )
        );
        let teardown_address =
            BasicPersistent::<LargeSampledObject, StrongPersistentPolicy>::get(teardown_obj) as *mut rt::c_void;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq_wrap_iter::<*mut rt::c_void>(
                        find_ptr___wrap_iter_2::<*mut *mut rt::c_void, *mut rt::c_void, *mut rt::c_void>(
                            VectorVoidPtrAllocator_2::begin(&raw mut sampler.freed),
                            VectorVoidPtrAllocator_2::end(&raw mut sampler.freed),
                            &raw const teardown_address
                        ),
                        VectorVoidPtrAllocator_2::end(&raw mut sampler.freed)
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
                            __data: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        373,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"std::find(sampler.freed.begin(), sampler.freed.end(), teardown_address) == sampler.freed.end()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Destroy the heap. Remaining sampled objects should notify on_freed.
        UniquePtrHeap::reset_heap(&raw mut heap, std::ptr::null_mut::<heap::Heap>());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!eq_wrap_iter::<*mut rt::c_void>(
                        find_ptr___wrap_iter_2::<*mut *mut rt::c_void, *mut rt::c_void, *mut rt::c_void>(
                            VectorVoidPtrAllocator_2::begin(&raw mut sampler.freed),
                            VectorVoidPtrAllocator_2::end(&raw mut sampler.freed),
                            &raw const teardown_address
                        ),
                        VectorVoidPtrAllocator_2::end(&raw mut sampler.freed)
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
                            __data: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        378,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"std::find(sampler.freed.begin(), sampler.freed.end(), teardown_address) != sampler.freed.end()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_cppgc_allocation_test_allocation_sampler_test_test_info() {
    *CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCppgcAllocationTestAllocationSamplerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocationSampler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    299,
                );
                t_2.live()
            },
            get_type_id_cppgc_allocation_test(),
            SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                299,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                299,
            ),
            UniquePtrCppgcAllocationTestAllocationSamplerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CppgcAllocationTestAllocationSamplerTest>>(TestFactoryImplVtable::<CppgcAllocationTestAllocationSamplerTest>::new_cppgc_allocation_test_allocation_sampler_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppgcAllocationTestAllocationSamplerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CppgcAllocationTest::construct(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CppgcAllocationTest::destroy(this as *mut CppgcAllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestAllocationSamplerTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestAllocationSamplerTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestAllocationSamplerTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestAllocationSamplerTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestAllocationSamplerTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestAllocationSamplerTest),
    pub setup: unsafe fn(*mut CppgcAllocationTestAllocationSamplerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestAllocationSamplerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTestAllocationSamplerTestVtable {
        destroy: CppgcAllocationTestAllocationSamplerTest::destroy,
        delete: |p0| unsafe {
            CppgcAllocationTestAllocationSamplerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CppgcAllocationTestAllocationSamplerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest {
    pub base: CppgcAllocationTest,
}

impl CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(TestAllocationSampler, sampler = TestAllocationSampler::new());
        sampler.sample_interval = 1024;
        rt::scoped!(shared_ptr<TestPlatform>, platform = make_shared_2::<TestPlatform>());
        rt::scoped!(HeapOptions, options = HeapOptions::new());
        options.allocation_sampler = &raw mut sampler as *mut AllocationSampler;
        rt::scoped!(
            UniquePtrHeap,
            heap = heap::Heap::create(
                <shared_ptr<Platform>>::from_shared_ptr_test_platform(platform),
                &mut rt::scoped(HeapOptions::new_move(&raw mut options)).0
            )
        );
        // Allocating an object in normal space larger than sample_interval should
        // succeed without infinite recursion or crashing, and clamp LAB
        // appropriately.
        let obj = make_garbage_collected_allocation_handle::<
            LargeNormalObject,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<LargeNormalObject, { CanContainMixins::No as i32 }>,
            0,
        >(heap::Heap::get_allocation_handle(heap.arrow()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_3::<LargeNormalObject>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"obj".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const obj,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        399,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_usize_u32(
                &raw mut gtest_ar,
                c"sampler.allocations.size()".as_ptr(),
                c"1u".as_ptr(),
                &VectorTestAllocationSamplerAllocation::size(&raw const sampler.allocations),
                &1,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        400,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_void::<LargeNormalObject>(
                &raw mut gtest_ar,
                c"obj".as_ptr(),
                c"sampler.allocations.back().address".as_ptr(),
                &raw const obj,
                &raw const (*VectorTestAllocationSamplerAllocation::back(&raw mut sampler.allocations)).address,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        401,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_OBJECT_LARGER_THAN_SAMPLE_INTERVAL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_cppgc_allocation_test_allocation_sampler_object_larger_than_sample_interval_test_test_info() {
    *CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_OBJECT_LARGER_THAN_SAMPLE_INTERVAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocationSamplerObjectLargerThanSampleInterval".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    381,
                );
                t_2.live()
            },
            get_type_id_cppgc_allocation_test(),
            SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                381,
            ),
            UniquePtrCppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest>>(TestFactoryImplVtable::<CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest>::new_cppgc_allocation_test_allocation_sampler_object_larger_than_sample_interval_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeNormalObject {
    pub data: [i8; 2048],
}

impl CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CppgcAllocationTest::construct(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_OBJECT_LARGER_THAN_SAMPLE_INTERVAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CppgcAllocationTest::destroy(this as *mut CppgcAllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest),
    pub setup: unsafe fn(
        *mut CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_OBJECT_LARGER_THAN_SAMPLE_INTERVAL_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTestVtable {
        destroy: CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest::destroy,
        delete: |p0| unsafe {
            CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableCustomSpaceForSampler {
    pub base: CustomSpace<CompactableCustomSpaceForSampler>,
}

impl CompactableCustomSpaceForSampler {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::new() };
        this.base.base.vptr = &raw const COMPACTABLE_CUSTOM_SPACE_FOR_SAMPLER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CustomSpace::<Self>::destroy(this as *mut CustomSpace<Self>); }

    pub const SPACE_INDEX: CustomSpaceIndex = CustomSpaceIndex { value: 0 };

    pub const SUPPORTS_COMPACTION: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableCustomSpaceForSamplerVtable {
    pub destroy: unsafe fn(*mut CompactableCustomSpaceForSampler),
    pub delete: unsafe fn(*mut CompactableCustomSpaceForSampler),
    pub get_custom_space_index: unsafe fn(*const CompactableCustomSpaceForSampler) -> CustomSpaceIndex,
    pub is_compactable: unsafe fn(*const CompactableCustomSpaceForSampler) -> bool,
}

pub static COMPACTABLE_CUSTOM_SPACE_FOR_SAMPLER_VTABLE: rt::Const<(
    rt::VTable<CompactableCustomSpaceForSamplerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactableCustomSpaceForSamplerVtable {
        destroy: CompactableCustomSpaceForSampler::destroy,
        delete: |p0| unsafe {
            CompactableCustomSpaceForSampler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_custom_space_index: |p0| unsafe {
            CustomSpace::<CompactableCustomSpaceForSampler>::get_custom_space_index(
                p0 as *const CustomSpace<CompactableCustomSpaceForSampler>,
            )
        },
        is_compactable: |p0| unsafe {
            CustomSpace::<CompactableCustomSpaceForSampler>::is_compactable(
                p0 as *const CustomSpace<CompactableCustomSpaceForSampler>,
            )
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MovableSampledGCed {
    pub id: usize,
}

impl MovableSampledGCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { id: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MovableSampledHolder {
    pub objects: [BasicMemberMovableSampledGCed; 2],
}

impl MovableSampledHolder {
    #[inline]
    pub unsafe fn construct(this: *mut Self, allocation_handle: *mut AllocationHandle) {
        (*this).objects = [BasicMemberMovableSampledGCed::new(), BasicMemberMovableSampledGCed::new()];
        BasicMemberMovableSampledGCed::assign_ptr(
            &raw mut (*this).objects[0],
            make_garbage_collected_movable_sampled_g_ced(allocation_handle),
        );
        BasicMemberMovableSampledGCed::assign_ptr(
            &raw mut (*this).objects[1],
            make_garbage_collected_movable_sampled_g_ced(allocation_handle),
        );
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        for i in 0..2i32 {
            Visitor::trace_3::<MovableSampledGCed>(
                visitor,
                (&raw const (*this).objects as *const BasicMemberMovableSampledGCed).offset(i as isize),
            );
            Visitor::register_movable_reference::<MovableSampledGCed>(
                visitor,
                BasicMemberMovableSampledGCed::get_slot_for_testing(
                    (&raw const (*this).objects as *const BasicMemberMovableSampledGCed).offset(i as isize),
                ),
            );
        }
    }
}

impl unified_heap_snapshot_unittest::Construct<AllocationHandle> for MovableSampledHolder {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, allocation_handle: *mut AllocationHandle) {
        MovableSampledHolder::construct(this, allocation_handle)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestAllocationSamplerCompactionTest {
    pub base: CppgcAllocationTest,
}

impl CppgcAllocationTestAllocationSamplerCompactionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(TestAllocationSampler, sampler = TestAllocationSampler::new());
        sampler.sample_interval = size_of::<MovableSampledGCed>();
        rt::scoped!(shared_ptr<TestPlatform>, platform = make_shared_2::<TestPlatform>());
        rt::scoped!(HeapOptions, options = HeapOptions::new());
        options.allocation_sampler = &raw mut sampler as *mut AllocationSampler;
        VectorCustomSpaceBase::emplace_back_compactable_custom_space_for_sampler(
            &raw mut options.custom_spaces,
            &mut rt::scoped(make_unique::<CompactableCustomSpaceForSampler>(CompactableCustomSpaceForSampler::new())).0,
        );
        rt::scoped!(
            UniquePtrHeap,
            heap = heap::Heap::create(
                <shared_ptr<Platform>>::from_shared_ptr_test_platform(platform),
                &mut rt::scoped(HeapOptions::new_move(&raw mut options)).0
            )
        );
        rt::object!(
            holder = BasicPersistent::<MovableSampledHolder, StrongPersistentPolicy>::construct_movable_sampled_holder(
                make_garbage_collected_3::<AllocationHandle, MovableSampledHolder>(
                    heap::Heap::get_allocation_handle(heap.arrow()),
                    heap::Heap::get_allocation_handle(heap.arrow())
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_460_VALUE.p() })
            )
        );
        let first_address = BasicMemberMovableSampledGCed::get(
            &raw const (*BasicPersistent::<MovableSampledHolder, StrongPersistentPolicy>::arrow(holder)).objects[0],
        ) as *mut rt::c_void;
        let original_address = BasicMemberMovableSampledGCed::get(
            &raw const (*BasicPersistent::<MovableSampledHolder, StrongPersistentPolicy>::arrow(holder)).objects[1],
        ) as *mut rt::c_void;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_void_mutrtcvoid(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"original_address".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const original_address,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        456,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_void_void(
                &raw mut gtest_ar,
                c"first_address".as_ptr(),
                c"original_address".as_ptr(),
                &raw const first_address,
                &raw const original_address,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        457,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_void_void_3(
                &raw mut gtest_ar,
                c"original_address".as_ptr(),
                c"sampler.allocations.back().address".as_ptr(),
                &raw const original_address,
                &raw const (*VectorTestAllocationSamplerAllocation::back(&raw mut sampler.allocations)).address,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        458,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let expected_size = (*VectorTestAllocationSamplerAllocation::back(&raw mut sampler.allocations)).size;
        // Start incremental GC with compaction enabled, free objects[0], and compact
        // so that objects[1] is relocated to objects[0]'s former address.
        let internal_heap = Heap::from(heap.get());
        let compactor = HeapBase::compactor(internal_heap as *mut HeapBase);
        Compactor::enable_for_next_gc_for_testing(compactor);
        Compactor::initialize_if_should_compact(
            compactor,
            HeapMarkingType::Incremental,
            EmbedderStackState::NoHeapPointers,
        );
        Heap::start_incremental_garbage_collection(internal_heap, GCConfig::precise_incremental_config());
        BasicMemberMovableSampledGCed::assign_mutrtcvoid(
            &raw mut (*BasicPersistent::<MovableSampledHolder, StrongPersistentPolicy>::arrow(holder)).objects[0],
            std::ptr::null_mut::<rt::c_void>(),
        );
        MarkerBase::finish_marking(
            HeapBase::marker(internal_heap as *const HeapBase),
            EmbedderStackState::NoHeapPointers,
        );
        UniquePtrMarkerBase::reset_marker_base(
            HeapBase::get_marker_ref_for_testing(internal_heap as *mut HeapBase),
            std::ptr::null_mut::<MarkerBase>(),
        );
        HeapBase::filter_sampled_objects(internal_heap as *mut HeapBase);
        let compactable_space_handling = Compactor::compact_spaces_if_enabled(compactor);
        Sweeper::start(
            HeapBase::sweeper(internal_heap as *mut HeapBase),
            SweepingConfig {
                sweeping_type: HeapSweepingType::Atomic,
                compactable_space_handling,
                free_memory_handling: FreeMemoryHandling::RetainMemory,
            },
        );
        Sweeper::finish_if_running(HeapBase::sweeper(internal_heap as *mut HeapBase));
        let current_address = BasicMemberMovableSampledGCed::get(
            &raw const (*BasicPersistent::<MovableSampledHolder, StrongPersistentPolicy>::arrow(holder)).objects[1],
        ) as *mut rt::c_void;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_void_void(
                &raw mut gtest_ar,
                c"current_address".as_ptr(),
                c"original_address".as_ptr(),
                &raw const current_address,
                &raw const original_address,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        480,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_void_void_3(
                &raw mut gtest_ar,
                c"current_address".as_ptr(),
                c"first_address".as_ptr(),
                &raw const current_address,
                &raw const first_address,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        481,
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
                    assertion_result: AssertionResult::from_bool(!eq_wrap_iter::<*mut rt::c_void>(
                        find_ptr___wrap_iter_2::<*mut *mut rt::c_void, *mut rt::c_void, *mut rt::c_void>(
                            VectorVoidPtrAllocator_2::begin(&raw mut sampler.freed),
                            VectorVoidPtrAllocator_2::end(&raw mut sampler.freed),
                            &raw const original_address
                        ),
                        VectorVoidPtrAllocator_2::end(&raw mut sampler.freed)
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
                            __data: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        483,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"std::find(sampler.freed.begin(), sampler.freed.end(), original_address) != sampler.freed.end()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_void_void_3(
                &raw mut gtest_ar,
                c"current_address".as_ptr(),
                c"sampler.allocations.back().address".as_ptr(),
                &raw const current_address,
                &raw const (*VectorTestAllocationSamplerAllocation::back(&raw mut sampler.allocations)).address,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        484,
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
                c"expected_size".as_ptr(),
                c"sampler.allocations.back().size".as_ptr(),
                &raw const expected_size,
                &raw const (*VectorTestAllocationSamplerAllocation::back(&raw mut sampler.allocations)).size,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        485,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Clear root and trigger GC. The object at its relocated address should now
        // be freed.
        VectorVoidPtrAllocator_2::clear(&raw mut sampler.freed);
        BasicPersistent::<MovableSampledHolder, StrongPersistentPolicy>::clear(holder);
        heap::Heap::force_garbage_collection_slow(
            heap.arrow(),
            c"Testing".as_ptr(),
            c"Testing".as_ptr(),
            EmbedderStackState::NoHeapPointers,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!eq_wrap_iter::<*mut rt::c_void>(
                        find_ptr___wrap_iter_2::<*mut *mut rt::c_void, *mut rt::c_void, *mut rt::c_void>(
                            VectorVoidPtrAllocator_2::begin(&raw mut sampler.freed),
                            VectorVoidPtrAllocator_2::end(&raw mut sampler.freed),
                            &raw const current_address
                        ),
                        VectorVoidPtrAllocator_2::end(&raw mut sampler.freed)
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
                            __data: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        494,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"std::find(sampler.freed.begin(), sampler.freed.end(), current_address) != sampler.freed.end()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_COMPACTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_cppgc_allocation_test_allocation_sampler_compaction_test_test_info() {
    *CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_COMPACTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCppgcAllocationTestAllocationSamplerCompactionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocationSamplerCompaction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    441,
                );
                t_2.live()
            },
            get_type_id_cppgc_allocation_test(),
            SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                441,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                441,
            ),
            UniquePtrCppgcAllocationTestAllocationSamplerCompactionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CppgcAllocationTestAllocationSamplerCompactionTest>>(TestFactoryImplVtable::<CppgcAllocationTestAllocationSamplerCompactionTest>::new_cppgc_allocation_test_allocation_sampler_compaction_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppgcAllocationTestAllocationSamplerCompactionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CppgcAllocationTest::construct(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_COMPACTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CppgcAllocationTest::destroy(this as *mut CppgcAllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestAllocationSamplerCompactionTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestAllocationSamplerCompactionTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestAllocationSamplerCompactionTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestAllocationSamplerCompactionTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestAllocationSamplerCompactionTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestAllocationSamplerCompactionTest),
    pub setup: unsafe fn(*mut CppgcAllocationTestAllocationSamplerCompactionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_COMPACTION_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestAllocationSamplerCompactionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTestAllocationSamplerCompactionTestVtable {
        destroy: CppgcAllocationTestAllocationSamplerCompactionTest::destroy,
        delete: |p0| unsafe {
            CppgcAllocationTestAllocationSamplerCompactionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CppgcAllocationTestAllocationSamplerCompactionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
