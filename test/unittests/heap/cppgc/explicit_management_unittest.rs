// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/explicit-management-unittest.cc

use crate::include::cppgc::allocation::AdditionalBytes;
use crate::include::cppgc::explicit_management::{FreeUnreferencedObject, Resize};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_0115, unique_ptr_2096, unique_ptr_5973, unique_ptr_63b1, unique_ptr_9545,
    unique_ptr_b20f, unique_ptr_bc5c, unique_ptr_c1aa, unique_ptr_ec57, unique_ptr_f2ff,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::copies::base::macros::RoundUp_8_usize;
use crate::src::heap::cppgc_internal::free_list::{FreeList, FreeList_Block};
use crate::src::heap::cppgc_internal::globals::kLargeObjectSizeThreshold;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage};
use crate::src::heap::cppgc_internal::heap_space::NormalPageSpace;
use crate::src::heap::cppgc_internal::object_allocator::ObjectAllocator;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_DynamicallySized, MakeGarbageCollected_DynamicallySized_AdditionalBytes,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_ExplicitManagementTest;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest_vtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTest),
    pub delete: unsafe fn(*mut ExplicitManagementTest),
    pub SetUp: unsafe fn(*mut ExplicitManagementTest),
    pub TearDown: unsafe fn(*mut ExplicitManagementTest),
    pub TestBody: unsafe fn(*mut ExplicitManagementTest),
    pub Setup: unsafe fn(*mut ExplicitManagementTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ExplicitManagementTest_VTABLE: rt::Const<(rt::VTable<ExplicitManagementTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExplicitManagementTest_vtable {
            destroy: ExplicitManagementTest::dtor,
            delete: |p0| unsafe {
                ExplicitManagementTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: ExplicitManagementTest::TearDown,
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ExplicitManagementTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const ExplicitManagementTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }

    #[inline]
    pub unsafe fn AllocatedObjectSize(this: *const Self) -> usize {
        let heap = Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap));
        StatsCollector::NotifySafePointForTesting(HeapBase::stats_collector(heap as *mut HeapBase));
        StatsCollector::allocated_object_size(HeapBase::stats_collector(heap as *mut HeapBase))
    }

    #[inline]
    pub unsafe fn ResetLinearAllocationBuffers(this: *const Self) {
        ObjectAllocator::ResetLinearAllocationBuffers(HeapBase::object_allocator(Heap::internal_From_Heap_ptr_ec67b(
            TestWithHeap::GetHeap(this as *const TestWithHeap),
        ) as *mut HeapBase));
    }

    #[inline]
    pub unsafe fn TearDown(this: *mut Self) {
        TestWithHeap::PreciseGC(this as *mut TestWithHeap);
        Test::TearDown(&raw mut (*(this as *mut TestWithHeap)).base.base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DynamicallySized {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest_FreeRegularObjectToLAB_Test {
    pub base: ExplicitManagementTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest_FreeRegularObjectToLAB_Test_vtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTest_FreeRegularObjectToLAB_Test),
    pub delete: unsafe fn(*mut ExplicitManagementTest_FreeRegularObjectToLAB_Test),
    pub SetUp: unsafe fn(*mut ExplicitManagementTest_FreeRegularObjectToLAB_Test),
    pub TearDown: unsafe fn(*mut ExplicitManagementTest_FreeRegularObjectToLAB_Test),
    pub TestBody: unsafe fn(*mut ExplicitManagementTest_FreeRegularObjectToLAB_Test),
    pub Setup:
        unsafe fn(*mut ExplicitManagementTest_FreeRegularObjectToLAB_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ExplicitManagementTest_FreeRegularObjectToLAB_Test_VTABLE: rt::Const<(
    rt::VTable<ExplicitManagementTest_FreeRegularObjectToLAB_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExplicitManagementTest_FreeRegularObjectToLAB_Test_vtable {
        destroy: ExplicitManagementTest_FreeRegularObjectToLAB_Test::dtor,
        delete: |p0| unsafe {
            ExplicitManagementTest_FreeRegularObjectToLAB_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ExplicitManagementTest::TearDown(p0 as *mut ExplicitManagementTest) },
        TestBody: ExplicitManagementTest_FreeRegularObjectToLAB_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ExplicitManagementTest_FreeRegularObjectToLAB_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ExplicitManagementTest::ctor(this as *mut ExplicitManagementTest);
        *(this as *mut *const rt::Table) =
            &raw const ExplicitManagementTest_FreeRegularObjectToLAB_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let o = MakeGarbageCollected_DynamicallySized(crate::include::cppgc::heap::Heap::GetAllocationHandle(
            TestWithHeap::GetHeap(&raw const (*this).base.base),
        ));
        let space = NormalPageSpace::internal_From_BaseSpace_ref_23387(BasePage::space(
            BasePage::internal_FromPayload_void_ptr_18f29(o as *mut rt::c_void),
        )) as *const NormalPageSpace;
        let lab = NormalPageSpace::linear_allocation_buffer_const(space);
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(o as *mut rt::c_void);
        let size = HeapObjectHeader::AllocatedSize_0(header);
        let needle = header as *mut u8;
        // Test checks freeing to LAB.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"lab.start()".as_ptr(),
                c"header.ObjectEnd()".as_ptr(),
                &(*lab).start(),
                &HeapObjectHeader::ObjectEnd_0(header),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let lab_size_before_free = (*lab).size();
        let allocated_size_before = ExplicitManagementTest::AllocatedObjectSize(this as *const ExplicitManagementTest);
        FreeUnreferencedObject::<DynamicallySized>(TestWithHeap::GetHeapHandle(&raw const (*this).base.base), o);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"lab.start()".as_ptr(),
                c"reinterpret_cast<Address>(needle)".as_ptr(),
                &(*lab).start(),
                &{ needle },
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"lab_size_before_free + size".as_ptr(),
                c"lab.size()".as_ptr(),
                &lab_size_before_free.wrapping_add(size),
                &(*lab).size(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        // LAB is included in allocated object size, so no change is expected.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"allocated_size_before".as_ptr(),
                c"AllocatedObjectSize()".as_ptr(),
                &raw const allocated_size_before,
                &ExplicitManagementTest::AllocatedObjectSize(this as *const ExplicitManagementTest),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(FreeList::ContainsForTesting(
                    NormalPageSpace::free_list_const(space),
                    FreeList_Block { address: needle as *mut rt::c_void, size },
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        66,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"space.free_list().ContainsForTesting({needle, size})".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static ExplicitManagementTest_FreeRegularObjectToLAB_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ExplicitManagementTest_FreeRegularObjectToLAB_Test_test_info_() {
    *ExplicitManagementTest_FreeRegularObjectToLAB_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9545);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ExplicitManagementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FreeRegularObjectToLAB".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ExplicitManagementTest(),
            SuiteApiResolver::<ExplicitManagementTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver::<ExplicitManagementTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                49,
            ),
            unique_ptr_9545::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ExplicitManagementTest_FreeRegularObjectToLAB_Test>>(
                    TestFactoryImpl::<ExplicitManagementTest_FreeRegularObjectToLAB_Test>::internal_new_89268(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ExplicitManagementTest_FreeRegularObjectToLAB_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ExplicitManagementTest::dtor(this as *mut ExplicitManagementTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest_FreeRegularObjectToFreeList_Test {
    pub base: ExplicitManagementTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest_FreeRegularObjectToFreeList_Test_vtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTest_FreeRegularObjectToFreeList_Test),
    pub delete: unsafe fn(*mut ExplicitManagementTest_FreeRegularObjectToFreeList_Test),
    pub SetUp: unsafe fn(*mut ExplicitManagementTest_FreeRegularObjectToFreeList_Test),
    pub TearDown: unsafe fn(*mut ExplicitManagementTest_FreeRegularObjectToFreeList_Test),
    pub TestBody: unsafe fn(*mut ExplicitManagementTest_FreeRegularObjectToFreeList_Test),
    pub Setup: unsafe fn(
        *mut ExplicitManagementTest_FreeRegularObjectToFreeList_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ExplicitManagementTest_FreeRegularObjectToFreeList_Test_VTABLE: rt::Const<(
    rt::VTable<ExplicitManagementTest_FreeRegularObjectToFreeList_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExplicitManagementTest_FreeRegularObjectToFreeList_Test_vtable {
        destroy: ExplicitManagementTest_FreeRegularObjectToFreeList_Test::dtor,
        delete: |p0| unsafe {
            ExplicitManagementTest_FreeRegularObjectToFreeList_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ExplicitManagementTest::TearDown(p0 as *mut ExplicitManagementTest) },
        TestBody: ExplicitManagementTest_FreeRegularObjectToFreeList_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ExplicitManagementTest_FreeRegularObjectToFreeList_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ExplicitManagementTest::ctor(this as *mut ExplicitManagementTest);
        *(this as *mut *const rt::Table) =
            &raw const ExplicitManagementTest_FreeRegularObjectToFreeList_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let o = MakeGarbageCollected_DynamicallySized(crate::include::cppgc::heap::Heap::GetAllocationHandle(
            TestWithHeap::GetHeap(&raw const (*this).base.base),
        ));
        let space = NormalPageSpace::internal_From_BaseSpace_ref_23387(BasePage::space(
            BasePage::internal_FromPayload_void_ptr_18f29(o as *mut rt::c_void),
        )) as *const NormalPageSpace;
        let lab = NormalPageSpace::linear_allocation_buffer_const(space);
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(o as *mut rt::c_void);
        let size = HeapObjectHeader::AllocatedSize_0(header);
        let needle = header as *mut u8;
        // Test checks freeing to free list.
        ExplicitManagementTest::ResetLinearAllocationBuffers(this as *const ExplicitManagementTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"lab.start()".as_ptr(),
                c"nullptr".as_ptr(),
                &(*lab).start(),
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let allocated_size_before = ExplicitManagementTest::AllocatedObjectSize(this as *const ExplicitManagementTest);
        FreeUnreferencedObject::<DynamicallySized>(TestWithHeap::GetHeapHandle(&raw const (*this).base.base), o);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"lab.start()".as_ptr(),
                c"nullptr".as_ptr(),
                &(*lab).start(),
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"allocated_size_before - size".as_ptr(),
                c"AllocatedObjectSize()".as_ptr(),
                &allocated_size_before.wrapping_sub(size),
                &ExplicitManagementTest::AllocatedObjectSize(this as *const ExplicitManagementTest),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(FreeList::ContainsForTesting(
                    NormalPageSpace::free_list_const(space),
                    FreeList_Block { address: needle as *mut rt::c_void, size },
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        84,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"space.free_list().ContainsForTesting({needle, size})".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static ExplicitManagementTest_FreeRegularObjectToFreeList_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ExplicitManagementTest_FreeRegularObjectToFreeList_Test_test_info_() {
    *ExplicitManagementTest_FreeRegularObjectToFreeList_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ec57);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ExplicitManagementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FreeRegularObjectToFreeList".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ExplicitManagementTest(),
            SuiteApiResolver::<ExplicitManagementTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<ExplicitManagementTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                69,
            ),
            unique_ptr_ec57::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ExplicitManagementTest_FreeRegularObjectToFreeList_Test>>(
                    TestFactoryImpl::<ExplicitManagementTest_FreeRegularObjectToFreeList_Test>::internal_new_22cf1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ExplicitManagementTest_FreeRegularObjectToFreeList_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ExplicitManagementTest::dtor(this as *mut ExplicitManagementTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest_FreeLargeObject_Test {
    pub base: ExplicitManagementTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest_FreeLargeObject_Test_vtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTest_FreeLargeObject_Test),
    pub delete: unsafe fn(*mut ExplicitManagementTest_FreeLargeObject_Test),
    pub SetUp: unsafe fn(*mut ExplicitManagementTest_FreeLargeObject_Test),
    pub TearDown: unsafe fn(*mut ExplicitManagementTest_FreeLargeObject_Test),
    pub TestBody: unsafe fn(*mut ExplicitManagementTest_FreeLargeObject_Test),
    pub Setup: unsafe fn(*mut ExplicitManagementTest_FreeLargeObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ExplicitManagementTest_FreeLargeObject_Test_VTABLE: rt::Const<(
    rt::VTable<ExplicitManagementTest_FreeLargeObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExplicitManagementTest_FreeLargeObject_Test_vtable {
        destroy: ExplicitManagementTest_FreeLargeObject_Test::dtor,
        delete: |p0| unsafe {
            ExplicitManagementTest_FreeLargeObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ExplicitManagementTest::TearDown(p0 as *mut ExplicitManagementTest) },
        TestBody: ExplicitManagementTest_FreeLargeObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ExplicitManagementTest_FreeLargeObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ExplicitManagementTest::ctor(this as *mut ExplicitManagementTest);
        *(this as *mut *const rt::Table) =
            &raw const ExplicitManagementTest_FreeLargeObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let o = MakeGarbageCollected_DynamicallySized_AdditionalBytes(
            crate::include::cppgc::heap::Heap::GetAllocationHandle(TestWithHeap::GetHeap(&raw const (*this).base.base)),
            AdditionalBytes::new(kLargeObjectSizeThreshold as u32),
        );
        let page = BasePage::internal_FromPayload_void_ptr_18f29(o as *mut rt::c_void) as *const BasePage;
        let heap = BasePage::heap(page);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BasePage::is_large(page)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        93,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"page->is_large()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let needle = o as *const u8;
        let size = LargePage::PayloadSize(LargePage::internal_From_BasePage_ptr_61197(page));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_168_6fdf1::<u8>(PageBackend::Lookup(
                    HeapBase::page_backend(heap),
                    needle,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        96,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap.page_backend()->Lookup(needle)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let allocated_size_before = ExplicitManagementTest::AllocatedObjectSize(this as *const ExplicitManagementTest);
        FreeUnreferencedObject::<DynamicallySized>(TestWithHeap::GetHeapHandle(&raw const (*this).base.base), o);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_168_6fdf1::<u8>(PageBackend::Lookup(
                    HeapBase::page_backend(heap),
                    needle,
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        99,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap.page_backend()->Lookup(needle)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"allocated_size_before - size".as_ptr(),
                c"AllocatedObjectSize()".as_ptr(),
                &allocated_size_before.wrapping_sub(size),
                &ExplicitManagementTest::AllocatedObjectSize(this as *const ExplicitManagementTest),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static ExplicitManagementTest_FreeLargeObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ExplicitManagementTest_FreeLargeObject_Test_test_info_() {
    *ExplicitManagementTest_FreeLargeObject_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b20f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ExplicitManagementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FreeLargeObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ExplicitManagementTest(),
            SuiteApiResolver::<ExplicitManagementTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                87,
            ),
            SuiteApiResolver::<ExplicitManagementTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                87,
            ),
            unique_ptr_b20f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ExplicitManagementTest_FreeLargeObject_Test>>(
                    TestFactoryImpl::<ExplicitManagementTest_FreeLargeObject_Test>::internal_new_615d8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ExplicitManagementTest_FreeLargeObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ExplicitManagementTest::dtor(this as *mut ExplicitManagementTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest_FreeBailsOutDuringGC_Test {
    pub base: ExplicitManagementTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest_FreeBailsOutDuringGC_Test_vtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTest_FreeBailsOutDuringGC_Test),
    pub delete: unsafe fn(*mut ExplicitManagementTest_FreeBailsOutDuringGC_Test),
    pub SetUp: unsafe fn(*mut ExplicitManagementTest_FreeBailsOutDuringGC_Test),
    pub TearDown: unsafe fn(*mut ExplicitManagementTest_FreeBailsOutDuringGC_Test),
    pub TestBody: unsafe fn(*mut ExplicitManagementTest_FreeBailsOutDuringGC_Test),
    pub Setup:
        unsafe fn(*mut ExplicitManagementTest_FreeBailsOutDuringGC_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ExplicitManagementTest_FreeBailsOutDuringGC_Test_VTABLE: rt::Const<(
    rt::VTable<ExplicitManagementTest_FreeBailsOutDuringGC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExplicitManagementTest_FreeBailsOutDuringGC_Test_vtable {
        destroy: ExplicitManagementTest_FreeBailsOutDuringGC_Test::dtor,
        delete: |p0| unsafe {
            ExplicitManagementTest_FreeBailsOutDuringGC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ExplicitManagementTest::TearDown(p0 as *mut ExplicitManagementTest) },
        TestBody: ExplicitManagementTest_FreeBailsOutDuringGC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ExplicitManagementTest_FreeBailsOutDuringGC_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ExplicitManagementTest::ctor(this as *mut ExplicitManagementTest);
        *(this as *mut *const rt::Table) =
            &raw const ExplicitManagementTest_FreeBailsOutDuringGC_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let snapshot_before = ExplicitManagementTest::AllocatedObjectSize(this as *const ExplicitManagementTest);
        let o = MakeGarbageCollected_DynamicallySized(crate::include::cppgc::heap::Heap::GetAllocationHandle(
            TestWithHeap::GetHeap(&raw const (*this).base.base),
        ));
        let heap = BasePage::heap(BasePage::internal_FromPayload_void_ptr_18f29(o as *mut rt::c_void));
        HeapBase::SetInAtomicPauseForTesting(heap, true);
        let allocated_size_before = ExplicitManagementTest::AllocatedObjectSize(this as *const ExplicitManagementTest);
        FreeUnreferencedObject::<DynamicallySized>(TestWithHeap::GetHeapHandle(&raw const (*this).base.base), o);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"allocated_size_before".as_ptr(),
                c"AllocatedObjectSize()".as_ptr(),
                &raw const allocated_size_before,
                &ExplicitManagementTest::AllocatedObjectSize(this as *const ExplicitManagementTest),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        HeapBase::SetInAtomicPauseForTesting(heap, false);
        ExplicitManagementTest::ResetLinearAllocationBuffers(this as *const ExplicitManagementTest);
        FreeUnreferencedObject::<DynamicallySized>(TestWithHeap::GetHeapHandle(&raw const (*this).base.base), o);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"snapshot_before".as_ptr(),
                c"AllocatedObjectSize()".as_ptr(),
                &raw const snapshot_before,
                &ExplicitManagementTest::AllocatedObjectSize(this as *const ExplicitManagementTest),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        115,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static ExplicitManagementTest_FreeBailsOutDuringGC_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ExplicitManagementTest_FreeBailsOutDuringGC_Test_test_info_() {
    *ExplicitManagementTest_FreeBailsOutDuringGC_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bc5c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ExplicitManagementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FreeBailsOutDuringGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ExplicitManagementTest(),
            SuiteApiResolver::<ExplicitManagementTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                103,
            ),
            SuiteApiResolver::<ExplicitManagementTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                103,
            ),
            unique_ptr_bc5c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ExplicitManagementTest_FreeBailsOutDuringGC_Test>>(
                    TestFactoryImpl::<ExplicitManagementTest_FreeBailsOutDuringGC_Test>::internal_new_b9fe9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ExplicitManagementTest_FreeBailsOutDuringGC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ExplicitManagementTest::dtor(this as *mut ExplicitManagementTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest_GrowAtLAB_Test {
    pub base: ExplicitManagementTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest_GrowAtLAB_Test_vtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTest_GrowAtLAB_Test),
    pub delete: unsafe fn(*mut ExplicitManagementTest_GrowAtLAB_Test),
    pub SetUp: unsafe fn(*mut ExplicitManagementTest_GrowAtLAB_Test),
    pub TearDown: unsafe fn(*mut ExplicitManagementTest_GrowAtLAB_Test),
    pub TestBody: unsafe fn(*mut ExplicitManagementTest_GrowAtLAB_Test),
    pub Setup: unsafe fn(*mut ExplicitManagementTest_GrowAtLAB_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ExplicitManagementTest_GrowAtLAB_Test_VTABLE: rt::Const<(
    rt::VTable<ExplicitManagementTest_GrowAtLAB_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExplicitManagementTest_GrowAtLAB_Test_vtable {
        destroy: ExplicitManagementTest_GrowAtLAB_Test::dtor,
        delete: |p0| unsafe {
            ExplicitManagementTest_GrowAtLAB_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ExplicitManagementTest::TearDown(p0 as *mut ExplicitManagementTest) },
        TestBody: ExplicitManagementTest_GrowAtLAB_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ExplicitManagementTest_GrowAtLAB_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ExplicitManagementTest::ctor(this as *mut ExplicitManagementTest);
        *(this as *mut *const rt::Table) =
            &raw const ExplicitManagementTest_GrowAtLAB_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let o = MakeGarbageCollected_DynamicallySized(crate::include::cppgc::heap::Heap::GetAllocationHandle(
            TestWithHeap::GetHeap(&raw const (*this).base.base),
        ));
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(o as *mut rt::c_void);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!HeapObjectHeader::IsLargeObject_0(header)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        122,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!header.IsLargeObject()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let kFirstDelta: usize = 8;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Resize::<DynamicallySized>(
                    o,
                    AdditionalBytes::new(kFirstDelta as u32),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        125,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::Resize(*o, AdditionalBytes(kFirstDelta))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"RoundUp<kAllocationGranularity>(size_of_o + kFirstDelta)".as_ptr(),
                c"header.ObjectSize()".as_ptr(),
                &RoundUp_8_usize(size_of::<DynamicallySized>() + 8),
                &HeapObjectHeader::ObjectSize_0(header),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        let kSecondDelta: usize = 9;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Resize::<DynamicallySized>(
                    o,
                    AdditionalBytes::new(kSecondDelta as u32),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        129,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::Resize(*o, AdditionalBytes(kSecondDelta))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"RoundUp<kAllocationGranularity>(size_of_o + kSecondDelta)".as_ptr(),
                c"header.ObjectSize()".as_ptr(),
                &RoundUp_8_usize(size_of::<DynamicallySized>() + 9),
                &HeapObjectHeader::ObjectSize_0(header),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        // Second round didn't actually grow object because alignment restrictions
        // already forced it to be large enough on the first Grow().
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"RoundUp<kAllocationGranularity>(size_of_o + kFirstDelta)".as_ptr(),
                c"RoundUp<kAllocationGranularity>(size_of_o + kSecondDelta)".as_ptr(),
                &RoundUp_8_usize(size_of::<DynamicallySized>() + 8),
                &RoundUp_8_usize(size_of::<DynamicallySized>() + 9),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        let kThirdDelta: usize = 16;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Resize::<DynamicallySized>(
                    o,
                    AdditionalBytes::new(kThirdDelta as u32),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        137,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::Resize(*o, AdditionalBytes(kThirdDelta))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"RoundUp<kAllocationGranularity>(size_of_o + kThirdDelta)".as_ptr(),
                c"header.ObjectSize()".as_ptr(),
                &RoundUp_8_usize(size_of::<DynamicallySized>() + 16),
                &HeapObjectHeader::ObjectSize_0(header),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
    }
}

pub static ExplicitManagementTest_GrowAtLAB_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ExplicitManagementTest_GrowAtLAB_Test_test_info_() {
    *ExplicitManagementTest_GrowAtLAB_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c1aa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ExplicitManagementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GrowAtLAB".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ExplicitManagementTest(),
            SuiteApiResolver::<ExplicitManagementTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                118,
            ),
            SuiteApiResolver::<ExplicitManagementTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                118,
            ),
            unique_ptr_c1aa::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ExplicitManagementTest_GrowAtLAB_Test>>(TestFactoryImpl::<
                        ExplicitManagementTest_GrowAtLAB_Test,
                    >::internal_new_d2da6(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ExplicitManagementTest_GrowAtLAB_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ExplicitManagementTest::dtor(this as *mut ExplicitManagementTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest_GrowPastLargeObjectThreshold_Test {
    pub base: ExplicitManagementTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest_GrowPastLargeObjectThreshold_Test_vtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTest_GrowPastLargeObjectThreshold_Test),
    pub delete: unsafe fn(*mut ExplicitManagementTest_GrowPastLargeObjectThreshold_Test),
    pub SetUp: unsafe fn(*mut ExplicitManagementTest_GrowPastLargeObjectThreshold_Test),
    pub TearDown: unsafe fn(*mut ExplicitManagementTest_GrowPastLargeObjectThreshold_Test),
    pub TestBody: unsafe fn(*mut ExplicitManagementTest_GrowPastLargeObjectThreshold_Test),
    pub Setup: unsafe fn(
        *mut ExplicitManagementTest_GrowPastLargeObjectThreshold_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ExplicitManagementTest_GrowPastLargeObjectThreshold_Test_VTABLE: rt::Const<(
    rt::VTable<ExplicitManagementTest_GrowPastLargeObjectThreshold_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExplicitManagementTest_GrowPastLargeObjectThreshold_Test_vtable {
        destroy: ExplicitManagementTest_GrowPastLargeObjectThreshold_Test::dtor,
        delete: |p0| unsafe {
            ExplicitManagementTest_GrowPastLargeObjectThreshold_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ExplicitManagementTest::TearDown(p0 as *mut ExplicitManagementTest) },
        TestBody: ExplicitManagementTest_GrowPastLargeObjectThreshold_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ExplicitManagementTest_GrowPastLargeObjectThreshold_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ExplicitManagementTest::ctor(this as *mut ExplicitManagementTest);
        *(this as *mut *const rt::Table) =
            &raw const ExplicitManagementTest_GrowPastLargeObjectThreshold_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let o = MakeGarbageCollected_DynamicallySized(crate::include::cppgc::heap::Heap::GetAllocationHandle(
            TestWithHeap::GetHeap(&raw const (*this).base.base),
        ));
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(o as *mut rt::c_void);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!HeapObjectHeader::IsLargeObject_0(header)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        146,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!header.IsLargeObject()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Resize::<DynamicallySized>(
                    o,
                    AdditionalBytes::new(kLargeObjectSizeThreshold as u32),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        147,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::Resize(*o, AdditionalBytes(kLargeObjectSizeThreshold))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static ExplicitManagementTest_GrowPastLargeObjectThreshold_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ExplicitManagementTest_GrowPastLargeObjectThreshold_Test_test_info_() {
    *ExplicitManagementTest_GrowPastLargeObjectThreshold_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f2ff);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ExplicitManagementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GrowPastLargeObjectThreshold".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ExplicitManagementTest(),
            SuiteApiResolver::<ExplicitManagementTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                142,
            ),
            SuiteApiResolver::<ExplicitManagementTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                142,
            ),
            unique_ptr_f2ff::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ExplicitManagementTest_GrowPastLargeObjectThreshold_Test>>(
                    TestFactoryImpl::<ExplicitManagementTest_GrowPastLargeObjectThreshold_Test>::internal_new_6fdcb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ExplicitManagementTest_GrowPastLargeObjectThreshold_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ExplicitManagementTest::dtor(this as *mut ExplicitManagementTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest_GrowShrinkAtLAB_Test {
    pub base: ExplicitManagementTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest_GrowShrinkAtLAB_Test_vtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTest_GrowShrinkAtLAB_Test),
    pub delete: unsafe fn(*mut ExplicitManagementTest_GrowShrinkAtLAB_Test),
    pub SetUp: unsafe fn(*mut ExplicitManagementTest_GrowShrinkAtLAB_Test),
    pub TearDown: unsafe fn(*mut ExplicitManagementTest_GrowShrinkAtLAB_Test),
    pub TestBody: unsafe fn(*mut ExplicitManagementTest_GrowShrinkAtLAB_Test),
    pub Setup: unsafe fn(*mut ExplicitManagementTest_GrowShrinkAtLAB_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ExplicitManagementTest_GrowShrinkAtLAB_Test_VTABLE: rt::Const<(
    rt::VTable<ExplicitManagementTest_GrowShrinkAtLAB_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExplicitManagementTest_GrowShrinkAtLAB_Test_vtable {
        destroy: ExplicitManagementTest_GrowShrinkAtLAB_Test::dtor,
        delete: |p0| unsafe {
            ExplicitManagementTest_GrowShrinkAtLAB_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ExplicitManagementTest::TearDown(p0 as *mut ExplicitManagementTest) },
        TestBody: ExplicitManagementTest_GrowShrinkAtLAB_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ExplicitManagementTest_GrowShrinkAtLAB_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ExplicitManagementTest::ctor(this as *mut ExplicitManagementTest);
        *(this as *mut *const rt::Table) =
            &raw const ExplicitManagementTest_GrowShrinkAtLAB_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let o = MakeGarbageCollected_DynamicallySized(crate::include::cppgc::heap::Heap::GetAllocationHandle(
            TestWithHeap::GetHeap(&raw const (*this).base.base),
        ));
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(o as *mut rt::c_void);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!HeapObjectHeader::IsLargeObject_0(header)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        154,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!header.IsLargeObject()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let size_of_o: usize = size_of::<DynamicallySized>();
        let kDelta: usize = 27;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Resize::<DynamicallySized>(
                    o,
                    AdditionalBytes::new(kDelta as u32),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        157,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::Resize(*o, AdditionalBytes(kDelta))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"RoundUp<kAllocationGranularity>(size_of_o + kDelta)".as_ptr(),
                c"header.ObjectSize()".as_ptr(),
                &RoundUp_8_usize(size_of::<DynamicallySized>() + 27),
                &HeapObjectHeader::ObjectSize_0(header),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Resize::<DynamicallySized>(o, AdditionalBytes::new(0))),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        160,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::Resize(*o, AdditionalBytes(0))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"RoundUp<kAllocationGranularity>(size_of_o)".as_ptr(),
                c"header.ObjectSize()".as_ptr(),
                &RoundUp_8_usize(size_of_o),
                &HeapObjectHeader::ObjectSize_0(header),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static ExplicitManagementTest_GrowShrinkAtLAB_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ExplicitManagementTest_GrowShrinkAtLAB_Test_test_info_() {
    *ExplicitManagementTest_GrowShrinkAtLAB_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2096);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ExplicitManagementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GrowShrinkAtLAB".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ExplicitManagementTest(),
            SuiteApiResolver::<ExplicitManagementTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<ExplicitManagementTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                150,
            ),
            unique_ptr_2096::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ExplicitManagementTest_GrowShrinkAtLAB_Test>>(
                    TestFactoryImpl::<ExplicitManagementTest_GrowShrinkAtLAB_Test>::internal_new_4add0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ExplicitManagementTest_GrowShrinkAtLAB_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ExplicitManagementTest::dtor(this as *mut ExplicitManagementTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest_ShrinkFreeList_Test {
    pub base: ExplicitManagementTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest_ShrinkFreeList_Test_vtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTest_ShrinkFreeList_Test),
    pub delete: unsafe fn(*mut ExplicitManagementTest_ShrinkFreeList_Test),
    pub SetUp: unsafe fn(*mut ExplicitManagementTest_ShrinkFreeList_Test),
    pub TearDown: unsafe fn(*mut ExplicitManagementTest_ShrinkFreeList_Test),
    pub TestBody: unsafe fn(*mut ExplicitManagementTest_ShrinkFreeList_Test),
    pub Setup: unsafe fn(*mut ExplicitManagementTest_ShrinkFreeList_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ExplicitManagementTest_ShrinkFreeList_Test_VTABLE: rt::Const<(
    rt::VTable<ExplicitManagementTest_ShrinkFreeList_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExplicitManagementTest_ShrinkFreeList_Test_vtable {
        destroy: ExplicitManagementTest_ShrinkFreeList_Test::dtor,
        delete: |p0| unsafe {
            ExplicitManagementTest_ShrinkFreeList_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ExplicitManagementTest::TearDown(p0 as *mut ExplicitManagementTest) },
        TestBody: ExplicitManagementTest_ShrinkFreeList_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ExplicitManagementTest_ShrinkFreeList_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ExplicitManagementTest::ctor(this as *mut ExplicitManagementTest);
        *(this as *mut *const rt::Table) =
            &raw const ExplicitManagementTest_ShrinkFreeList_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let o = MakeGarbageCollected_DynamicallySized_AdditionalBytes(
            crate::include::cppgc::heap::Heap::GetAllocationHandle(TestWithHeap::GetHeap(&raw const (*this).base.base)),
            AdditionalBytes::new(ObjectAllocator::kSmallestSpaceSize as u32),
        );
        let space = NormalPageSpace::internal_From_BaseSpace_ref_23387(BasePage::space(
            BasePage::internal_FromPayload_void_ptr_18f29(o as *mut rt::c_void),
        )) as *const NormalPageSpace;
        // Force returning to free list by removing the LAB.
        ExplicitManagementTest::ResetLinearAllocationBuffers(this as *const ExplicitManagementTest);
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(o as *mut rt::c_void);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!HeapObjectHeader::IsLargeObject_0(header)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        172,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!header.IsLargeObject()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let size_of_o: usize = size_of::<DynamicallySized>();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Resize::<DynamicallySized>(o, AdditionalBytes::new(0))),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        174,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::Resize(*o, AdditionalBytes(0))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"RoundUp<kAllocationGranularity>(size_of_o)".as_ptr(),
                c"header.ObjectSize()".as_ptr(),
                &RoundUp_8_usize(size_of_o),
                &HeapObjectHeader::ObjectSize_0(header),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        175,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(FreeList::ContainsForTesting(
                    NormalPageSpace::free_list_const(space),
                    FreeList_Block {
                        address: HeapObjectHeader::ObjectEnd_0(header) as *mut rt::c_void,
                        size: ObjectAllocator::kSmallestSpaceSize,
                    },
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        177,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_15.p(), &raw const gtest_are_.assertion_result, c"space.free_list().ContainsForTesting( {header.ObjectEnd(), ObjectAllocator::kSmallestSpaceSize})".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub static ExplicitManagementTest_ShrinkFreeList_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ExplicitManagementTest_ShrinkFreeList_Test_test_info_() {
    *ExplicitManagementTest_ShrinkFreeList_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0115);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ExplicitManagementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ShrinkFreeList".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ExplicitManagementTest(),
            SuiteApiResolver::<ExplicitManagementTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                164,
            ),
            SuiteApiResolver::<ExplicitManagementTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                164,
            ),
            unique_ptr_0115::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ExplicitManagementTest_ShrinkFreeList_Test>>(
                    TestFactoryImpl::<ExplicitManagementTest_ShrinkFreeList_Test>::internal_new_3cfee(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ExplicitManagementTest_ShrinkFreeList_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ExplicitManagementTest::dtor(this as *mut ExplicitManagementTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test {
    pub base: ExplicitManagementTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test_vtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test),
    pub delete: unsafe fn(*mut ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test),
    pub SetUp: unsafe fn(*mut ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test),
    pub TearDown: unsafe fn(*mut ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test),
    pub TestBody: unsafe fn(*mut ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test),
    pub Setup: unsafe fn(
        *mut ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test_VTABLE: rt::Const<(
    rt::VTable<ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test_vtable {
        destroy: ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test::dtor,
        delete: |p0| unsafe {
            ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ExplicitManagementTest::TearDown(p0 as *mut ExplicitManagementTest) },
        TestBody: ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ExplicitManagementTest::ctor(this as *mut ExplicitManagementTest);
        *(this as *mut *const rt::Table) =
            &raw const ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let o = MakeGarbageCollected_DynamicallySized_AdditionalBytes(
            crate::include::cppgc::heap::Heap::GetAllocationHandle(TestWithHeap::GetHeap(&raw const (*this).base.base)),
            AdditionalBytes::new((ObjectAllocator::kSmallestSpaceSize - 1) as u32),
        );
        let space = NormalPageSpace::internal_From_BaseSpace_ref_23387(BasePage::space(
            BasePage::internal_FromPayload_void_ptr_18f29(o as *mut rt::c_void),
        )) as *const NormalPageSpace;
        // Force returning to free list by removing the LAB.
        ExplicitManagementTest::ResetLinearAllocationBuffers(this as *const ExplicitManagementTest);
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(o as *mut rt::c_void);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!HeapObjectHeader::IsLargeObject_0(header)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        188,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!header.IsLargeObject()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let size_of_o: usize = size_of::<DynamicallySized>();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Resize::<DynamicallySized>(o, AdditionalBytes::new(0))),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        190,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::Resize(*o, AdditionalBytes(0))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"RoundUp<kAllocationGranularity>( size_of_o + ObjectAllocator::kSmallestSpaceSize - 1)".as_ptr(),
                c"header.ObjectSize()".as_ptr(),
                &RoundUp_8_usize(size_of::<DynamicallySized>() + ObjectAllocator::kSmallestSpaceSize - 1),
                &HeapObjectHeader::ObjectSize_0(header),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        193,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(FreeList::ContainsForTesting(
                    NormalPageSpace::free_list_const(space),
                    FreeList_Block {
                        address: HeapObjectHeader::ObjectStart(header).add(RoundUp_8_usize(size_of_o))
                            as *mut rt::c_void,
                        size: ObjectAllocator::kSmallestSpaceSize - 1,
                    },
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        196,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_15.p(), &raw const gtest_are_.assertion_result, c"space.free_list().ContainsForTesting( {header.ObjectStart() + RoundUp<kAllocationGranularity>(size_of_o), ObjectAllocator::kSmallestSpaceSize - 1})".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub static ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test_test_info_() {
    *ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_63b1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ExplicitManagementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ShrinkFreeListBailoutAvoidFragmentation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ExplicitManagementTest(),
            SuiteApiResolver::<ExplicitManagementTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                180,
            ),
            SuiteApiResolver::<ExplicitManagementTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                180,
            ),
            unique_ptr_63b1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test>,
                >(TestFactoryImpl::<
                    ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test,
                >::internal_new_178c1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ExplicitManagementTest_ShrinkFreeListBailoutAvoidFragmentation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ExplicitManagementTest::dtor(this as *mut ExplicitManagementTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest_ResizeBailsOutDuringGC_Test {
    pub base: ExplicitManagementTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementTest_ResizeBailsOutDuringGC_Test_vtable {
    pub destroy: unsafe fn(*mut ExplicitManagementTest_ResizeBailsOutDuringGC_Test),
    pub delete: unsafe fn(*mut ExplicitManagementTest_ResizeBailsOutDuringGC_Test),
    pub SetUp: unsafe fn(*mut ExplicitManagementTest_ResizeBailsOutDuringGC_Test),
    pub TearDown: unsafe fn(*mut ExplicitManagementTest_ResizeBailsOutDuringGC_Test),
    pub TestBody: unsafe fn(*mut ExplicitManagementTest_ResizeBailsOutDuringGC_Test),
    pub Setup:
        unsafe fn(*mut ExplicitManagementTest_ResizeBailsOutDuringGC_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ExplicitManagementTest_ResizeBailsOutDuringGC_Test_VTABLE: rt::Const<(
    rt::VTable<ExplicitManagementTest_ResizeBailsOutDuringGC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExplicitManagementTest_ResizeBailsOutDuringGC_Test_vtable {
        destroy: ExplicitManagementTest_ResizeBailsOutDuringGC_Test::dtor,
        delete: |p0| unsafe {
            ExplicitManagementTest_ResizeBailsOutDuringGC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ExplicitManagementTest::TearDown(p0 as *mut ExplicitManagementTest) },
        TestBody: ExplicitManagementTest_ResizeBailsOutDuringGC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ExplicitManagementTest_ResizeBailsOutDuringGC_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ExplicitManagementTest::ctor(this as *mut ExplicitManagementTest);
        *(this as *mut *const rt::Table) =
            &raw const ExplicitManagementTest_ResizeBailsOutDuringGC_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let o = MakeGarbageCollected_DynamicallySized_AdditionalBytes(
            crate::include::cppgc::heap::Heap::GetAllocationHandle(TestWithHeap::GetHeap(&raw const (*this).base.base)),
            AdditionalBytes::new((ObjectAllocator::kSmallestSpaceSize - 1) as u32),
        );
        let heap = BasePage::heap(BasePage::internal_FromPayload_void_ptr_18f29(o as *mut rt::c_void));
        HeapBase::SetInAtomicPauseForTesting(heap, true);
        let allocated_size_before = ExplicitManagementTest::AllocatedObjectSize(this as *const ExplicitManagementTest);
        // Grow:
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Resize::<DynamicallySized>(
                    o,
                    AdditionalBytes::new(ObjectAllocator::kSmallestSpaceSize as u32),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        208,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::Resize(*o, AdditionalBytes(ObjectAllocator::kSmallestSpaceSize))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Shrink:
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Resize::<DynamicallySized>(o, AdditionalBytes::new(0))),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        210,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::Resize(*o, AdditionalBytes(0))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"allocated_size_before".as_ptr(),
                c"AllocatedObjectSize()".as_ptr(),
                &raw const allocated_size_before,
                &ExplicitManagementTest::AllocatedObjectSize(this as *const ExplicitManagementTest),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        HeapBase::SetInAtomicPauseForTesting(heap, false);
    }
}

pub static ExplicitManagementTest_ResizeBailsOutDuringGC_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ExplicitManagementTest_ResizeBailsOutDuringGC_Test_test_info_() {
    *ExplicitManagementTest_ResizeBailsOutDuringGC_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5973);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ExplicitManagementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ResizeBailsOutDuringGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ExplicitManagementTest(),
            SuiteApiResolver::<ExplicitManagementTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                199,
            ),
            SuiteApiResolver::<ExplicitManagementTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/explicit-management-unittest.cc".as_ptr(),
                199,
            ),
            unique_ptr_5973::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ExplicitManagementTest_ResizeBailsOutDuringGC_Test>>(
                    TestFactoryImpl::<ExplicitManagementTest_ResizeBailsOutDuringGC_Test>::internal_new_dde1f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ExplicitManagementTest_ResizeBailsOutDuringGC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ExplicitManagementTest::dtor(this as *mut ExplicitManagementTest); }
}
