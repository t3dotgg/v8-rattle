// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/allocation-unittest.cc

use crate::include::cppgc::common::embedder_stack_state;
use crate::include::cppgc::custom_space::{CustomSpace, CustomSpaceIndex};
use crate::include::cppgc::explicit_management::FreeUnreferencedObject;
use crate::include::cppgc::heap::{Heap_HeapOptions, heap_marking_type, heap_sweeping_type};
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::member::BasicMember_f489;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::platform::{AllocationSampler, Platform};
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::find::{__Cr_find_T_T_T_232_a6d55, find___wrap_iter_void_ptr_ptr};
use crate::lib::__iterator::wrap_iter::__Cr_op_eq_T_T_bc68b;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1e79_e1e79, __Cr_unique_ptr_6db7_f6db7, __Cr_unique_ptr_Heap_f7447, __Cr_unique_ptr_e1bb_7e1bb,
    __Cr_unique_ptr_fc70_dfc70, make_unique_T_712, unique_ptr_17b9, unique_ptr_193a, unique_ptr_3df3, unique_ptr_609f,
    unique_ptr_6926, unique_ptr_MarkerBase, unique_ptr_b510, unique_ptr_dabb,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{__Cr_vector_Allocation_f5873, vector_unique_ptr_CustomSpaceBase, vector_void_ptr};
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::heap::cppgc_internal::compactor::Compactor;
use crate::src::heap::cppgc_internal::globals::kLargeObjectSizeThreshold;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{
    GCConfig, SweepingConfig, collection_type, free_memory_handling, marking_config_is_forced_gc,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::NormalPage;
use crate::src::heap::cppgc_internal::marker::MarkerBase;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::test_::shared::copies::lib::__memory::shared_ptr::make_shared_TestPlatform_0;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_1c54, MakeGarbageCollected_8ff2, MakeGarbageCollected_AlignedCustomPadding_16,
    MakeGarbageCollected_CallbackInCtor_Lambda, MakeGarbageCollected_CustomPadding_16,
    MakeGarbageCollected_DoubleWordAligned, MakeGarbageCollected_HeapAllocatedArray,
    MakeGarbageCollected_LargeDoubleWordAligned, MakeGarbageCollected_LargeNormalObject,
    MakeGarbageCollected_LargeSampledObject, MakeGarbageCollected_MovableSampledGCed,
    MakeGarbageCollected_SampledObject, cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_3aef9,
};
use crate::test_::unittests::copies::lib::__algorithm::count::count_e374;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_9baeb, __Cr_source_location___impl_value_a393e,
    __Cr_source_location___impl_value_fc08e,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGE_usize_u32, CmpHelperNE_mutrtcvoid_20eb, CmpHelperNE_mutrtcvoid_void_ptr, CmpHelperNE_void_ptr_void_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_CppgcAllocationTest;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_819db,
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
pub struct CppgcAllocationTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_vtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTest),
    pub delete: unsafe fn(*mut CppgcAllocationTest),
    pub SetUp: unsafe fn(*mut CppgcAllocationTest),
    pub TearDown: unsafe fn(*mut CppgcAllocationTest),
    pub TestBody: unsafe fn(*mut CppgcAllocationTest),
    pub Setup: unsafe fn(*mut CppgcAllocationTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CppgcAllocationTest_VTABLE: rt::Const<(rt::VTable<CppgcAllocationTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CppgcAllocationTest_vtable {
            destroy: CppgcAllocationTest::dtor,
            delete: |p0| unsafe {
                CppgcAllocationTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CppgcAllocationTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const CppgcAllocationTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAllocatedArray {
    pub array_: [i8; HeapAllocatedArray::kArraySize as usize],
}

impl HeapAllocatedArray {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        for i in 0..Self::kArraySize {
            *(&raw mut (*this).array_ as *mut i8).offset(i as isize) = (i % 128) as i8;
        }
    }

    #[inline]
    pub unsafe fn at(this: *mut Self, i: usize) -> i8 { *(&raw mut (*this).array_ as *mut i8).add(i) }

    pub const kArraySize: i32 = 1000;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test {
    pub base: CppgcAllocationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test_vtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test),
    pub delete: unsafe fn(*mut CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test),
    pub SetUp: unsafe fn(*mut CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test),
    pub TearDown: unsafe fn(*mut CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test),
    pub TestBody: unsafe fn(*mut CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test),
    pub Setup: unsafe fn(
        *mut CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test_vtable {
        destroy: CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test::dtor,
        delete: |p0| unsafe {
            CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CppgcAllocationTest::ctor(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Allocate an object in the heap.
        let array =
            MakeGarbageCollected_HeapAllocatedArray(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        // Sanity check of the contents in the heap.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i32_i8_i8_ptr_i8_ptr_i32_ref_i8_ref_1415_128fc(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"array->at(0)".as_ptr(),
                &0,
                &HeapAllocatedArray::at(array, 0),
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i32_i8_i8_ptr_i8_ptr_i32_ref_i8_ref_1415_128fc(
                &raw mut gtest_ar,
                c"42".as_ptr(),
                c"array->at(42)".as_ptr(),
                &42,
                &HeapAllocatedArray::at(array, 42),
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i32_i8_i8_ptr_i8_ptr_i32_ref_i8_ref_1415_128fc(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"array->at(128)".as_ptr(),
                &0,
                &HeapAllocatedArray::at(array, 128),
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i32_i8_i8_ptr_i8_ptr_i32_ref_i8_ref_1415_128fc(
                &raw mut gtest_ar,
                c"999 % 128".as_ptr(),
                c"array->at(999)".as_ptr(),
                &(999 % 128),
                &HeapAllocatedArray::at(array, 999),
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test_test_info_() {
    *CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b510);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MakeGarbageCollectedPreservesPayload".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CppgcAllocationTest(),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                52,
            ),
            unique_ptr_b510::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test>,
                >(TestFactoryImpl::<
                    CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test,
                >::internal_new_15b47());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppgcAllocationTest_MakeGarbageCollectedPreservesPayload_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppgcAllocationTest::dtor(this as *mut CppgcAllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_ReuseMemoryFromFreelist_Test {
    pub base: CppgcAllocationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_ReuseMemoryFromFreelist_Test_vtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTest_ReuseMemoryFromFreelist_Test),
    pub delete: unsafe fn(*mut CppgcAllocationTest_ReuseMemoryFromFreelist_Test),
    pub SetUp: unsafe fn(*mut CppgcAllocationTest_ReuseMemoryFromFreelist_Test),
    pub TearDown: unsafe fn(*mut CppgcAllocationTest_ReuseMemoryFromFreelist_Test),
    pub TestBody: unsafe fn(*mut CppgcAllocationTest_ReuseMemoryFromFreelist_Test),
    pub Setup:
        unsafe fn(*mut CppgcAllocationTest_ReuseMemoryFromFreelist_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CppgcAllocationTest_ReuseMemoryFromFreelist_Test_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTest_ReuseMemoryFromFreelist_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTest_ReuseMemoryFromFreelist_Test_vtable {
        destroy: CppgcAllocationTest_ReuseMemoryFromFreelist_Test::dtor,
        delete: |p0| unsafe {
            CppgcAllocationTest_ReuseMemoryFromFreelist_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CppgcAllocationTest_ReuseMemoryFromFreelist_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CppgcAllocationTest_ReuseMemoryFromFreelist_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CppgcAllocationTest::ctor(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CppgcAllocationTest_ReuseMemoryFromFreelist_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Allocate 3 objects so that the address we look for below is not at the
        // start of the page.
        cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_3aef9(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_3aef9(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        let p1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_3aef9(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        // GC reclaims all objects. LABs are reset during the GC. Use a GC that does
        // not release memory back to the OS to ensure that memory is reused.
        Heap::CollectGarbage(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)),
            GCConfig {
                collection_type: collection_type::kMajor,
                stack_state: embedder_stack_state::kNoHeapPointers,
                marking_type: heap_marking_type::kAtomic,
                sweeping_type: heap_sweeping_type::kAtomic,
                free_memory_handling: free_memory_handling::kRetainMemory,
                is_forced_gc: marking_config_is_forced_gc::kForced,
            },
        );
        // Now the freed memory in the first GC should be reused. Allocating 3
        // objects again should suffice but allocating 5 to give the test some slack.
        let mut reused_memory_found = false;
        for _ in 0..5i32 {
            let p2 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_3aef9(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            ));
            if p1 == p2 {
                reused_memory_found = true;
                break;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(reused_memory_found),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        87,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reused_memory_found".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static CppgcAllocationTest_ReuseMemoryFromFreelist_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CppgcAllocationTest_ReuseMemoryFromFreelist_Test_test_info_() {
    *CppgcAllocationTest_ReuseMemoryFromFreelist_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6926);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReuseMemoryFromFreelist".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CppgcAllocationTest(),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                64,
            ),
            unique_ptr_6926::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CppgcAllocationTest_ReuseMemoryFromFreelist_Test>>(
                    TestFactoryImpl::<CppgcAllocationTest_ReuseMemoryFromFreelist_Test>::internal_new_d3994(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppgcAllocationTest_ReuseMemoryFromFreelist_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppgcAllocationTest::dtor(this as *mut CppgcAllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallbackInCtor {
    pub _empty: u8,
}

impl CallbackInCtor {
    #[inline]
    pub unsafe fn new_Lambda(
        callback: CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test_TestBody_Lambda,
    ) -> Self {
        let this = Self { _empty: 0 };
        CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test_TestBody_Lambda::call(
            &raw const callback,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test {
    pub base: CppgcAllocationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test_vtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test),
    pub delete: unsafe fn(*mut CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test),
    pub SetUp: unsafe fn(*mut CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test),
    pub TearDown: unsafe fn(*mut CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test),
    pub TestBody: unsafe fn(*mut CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test),
    pub Setup: unsafe fn(
        *mut CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test_vtable {
        destroy: CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test::dtor,
        delete: |p0| unsafe {
            CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CppgcAllocationTest::ctor(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let obj = MakeGarbageCollected_CallbackInCtor_Lambda(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &mut CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test_TestBody_Lambda {
                this_: this,
            },
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsFree_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(obj as *mut rt::c_void),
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
                            __data_: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(obj).IsFree()".as_ptr(),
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
    }
}

pub static CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test_test_info_() {
    *CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dabb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConservativeGCDuringAllocationDoesNotReclaimObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CppgcAllocationTest(),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                103,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                103,
            ),
            unique_ptr_dabb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test>,
                >(TestFactoryImpl::<
                    CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test,
                >::internal_new_82289());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppgcAllocationTest::dtor(this as *mut CppgcAllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test_TestBody_Lambda {
    pub this_: *mut CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test,
}

impl CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { TestWithHeap::ConservativeGC(&raw mut (*(*this).this_).base.base); }
}

// The test below requires that a large object is reused in the GC. This only
// reliably works on 64-bit builds using caged heap. On 32-bit builds large
// objects are mapped in individually and returned to the OS as a whole on
// reclamation.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObjectCheckingPayloadForZeroMemory {
    pub data: [i8; LargeObjectCheckingPayloadForZeroMemory::kDataSize],
}

impl LargeObjectCheckingPayloadForZeroMemory {
    pub const kDataSize: usize = kLargeObjectSizeThreshold + 1;

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        for i in 0..Self::kDataSize {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i32_i8_i8_ptr_i8_ptr_i32_ref_i8_ref_1415_74cda(
                    &raw mut gtest_ar,
                    c"0".as_ptr(),
                    c"data[i]".as_ptr(),
                    &0,
                    (&raw mut (*this).data as *mut i8).add(i),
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
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            124,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *LargeObjectCheckingPayloadForZeroMemory_destructor_calls.p() =
            (*LargeObjectCheckingPayloadForZeroMemory_destructor_calls.p()).wrapping_add(1);
    }
}

pub static LargeObjectCheckingPayloadForZeroMemory_destructor_calls: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_LargePagesAreZeroedOut_Test {
    pub base: CppgcAllocationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_LargePagesAreZeroedOut_Test_vtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTest_LargePagesAreZeroedOut_Test),
    pub delete: unsafe fn(*mut CppgcAllocationTest_LargePagesAreZeroedOut_Test),
    pub SetUp: unsafe fn(*mut CppgcAllocationTest_LargePagesAreZeroedOut_Test),
    pub TearDown: unsafe fn(*mut CppgcAllocationTest_LargePagesAreZeroedOut_Test),
    pub TestBody: unsafe fn(*mut CppgcAllocationTest_LargePagesAreZeroedOut_Test),
    pub Setup:
        unsafe fn(*mut CppgcAllocationTest_LargePagesAreZeroedOut_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CppgcAllocationTest_LargePagesAreZeroedOut_Test_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTest_LargePagesAreZeroedOut_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTest_LargePagesAreZeroedOut_Test_vtable {
        destroy: CppgcAllocationTest_LargePagesAreZeroedOut_Test::dtor,
        delete: |p0| unsafe {
            CppgcAllocationTest_LargePagesAreZeroedOut_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CppgcAllocationTest_LargePagesAreZeroedOut_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CppgcAllocationTest_LargePagesAreZeroedOut_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CppgcAllocationTest::ctor(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CppgcAllocationTest_LargePagesAreZeroedOut_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        *LargeObjectCheckingPayloadForZeroMemory_destructor_calls.p() = 0;
        let initial_object = MakeGarbageCollected_1c54(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        rt::memset_inline(
            &raw mut (*initial_object).data as *mut rt::c_void,
            0xffi32,
            LargeObjectCheckingPayloadForZeroMemory::kDataSize,
        );
        // GC ignores stack and thus frees the object.
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"LargeObjectCheckingPayloadForZeroMemory::destructor_calls".as_ptr(),
                &1,
                LargeObjectCheckingPayloadForZeroMemory_destructor_calls.p(),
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let new_object = MakeGarbageCollected_1c54(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        // If the following check fails, then the GC didn't reuse the underlying page
        // and the test doesn't check anything.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<LargeObjectCheckingPayloadForZeroMemory>(
                &raw mut gtest_ar,
                c"initial_object".as_ptr(),
                c"new_object".as_ptr(),
                &raw const initial_object,
                &raw const new_object,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        150,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static CppgcAllocationTest_LargePagesAreZeroedOut_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CppgcAllocationTest_LargePagesAreZeroedOut_Test_test_info_() {
    *CppgcAllocationTest_LargePagesAreZeroedOut_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fc70_dfc70);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LargePagesAreZeroedOut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CppgcAllocationTest(),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                135,
            ),
            __Cr_unique_ptr_fc70_dfc70::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CppgcAllocationTest_LargePagesAreZeroedOut_Test>>(
                    TestFactoryImpl::<CppgcAllocationTest_LargePagesAreZeroedOut_Test>::internal_new_1865d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppgcAllocationTest_LargePagesAreZeroedOut_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppgcAllocationTest::dtor(this as *mut CppgcAllocationTest); }
}

pub const kDoubleWord: usize = 2 * size_of::<*mut rt::c_void>();

pub const kWord: usize = size_of::<*mut rt::c_void>();

pub static kWord_: rt::Const<usize> = rt::Const::new(kWord);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct DoubleWordAligned {
    pub _empty: [u8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeDoubleWordAligned_vtable {
    pub Trace: unsafe fn(*const LargeDoubleWordAligned, *mut Visitor),
}

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct LargeDoubleWordAligned {
    pub vptr: *const rt::Table,
    pub array: [i8; kLargeObjectSizeThreshold],
}

pub static LargeDoubleWordAligned_VTABLE: rt::Const<(rt::VTable<LargeDoubleWordAligned_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LargeDoubleWordAligned_vtable { Trace: LargeDoubleWordAligned::Trace },
    },));

impl LargeDoubleWordAligned {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const LargeDoubleWordAligned_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPadding_16 {
    /// Gets allocated in using RegularSpaceType::kNormal4.
    pub base_size: [i8; 128],
    pub padding: [i8; 16],
}

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct AlignedCustomPadding_16 {
    /// Gets allocated in using RegularSpaceType::kNormal4.
    pub base_size: [i8; 128],
    pub padding: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_DoubleWordAlignedAllocation_Test {
    pub base: CppgcAllocationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_DoubleWordAlignedAllocation_Test_vtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTest_DoubleWordAlignedAllocation_Test),
    pub delete: unsafe fn(*mut CppgcAllocationTest_DoubleWordAlignedAllocation_Test),
    pub SetUp: unsafe fn(*mut CppgcAllocationTest_DoubleWordAlignedAllocation_Test),
    pub TearDown: unsafe fn(*mut CppgcAllocationTest_DoubleWordAlignedAllocation_Test),
    pub TestBody: unsafe fn(*mut CppgcAllocationTest_DoubleWordAlignedAllocation_Test),
    pub Setup:
        unsafe fn(*mut CppgcAllocationTest_DoubleWordAlignedAllocation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CppgcAllocationTest_DoubleWordAlignedAllocation_Test_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTest_DoubleWordAlignedAllocation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTest_DoubleWordAlignedAllocation_Test_vtable {
        destroy: CppgcAllocationTest_DoubleWordAlignedAllocation_Test::dtor,
        delete: |p0| unsafe {
            CppgcAllocationTest_DoubleWordAlignedAllocation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CppgcAllocationTest_DoubleWordAlignedAllocation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CppgcAllocationTest_DoubleWordAlignedAllocation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CppgcAllocationTest::ctor(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CppgcAllocationTest_DoubleWordAlignedAllocation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let gced =
            MakeGarbageCollected_DoubleWordAligned(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"reinterpret_cast<uintptr_t>(gced) & kAlignmentMask".as_ptr(),
                &0,
                &(gced as usize & CppgcAllocationTest_DoubleWordAlignedAllocation_Test_TestBody_kAlignmentMask),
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static CppgcAllocationTest_DoubleWordAlignedAllocation_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CppgcAllocationTest_DoubleWordAlignedAllocation_Test_test_info_() {
    *CppgcAllocationTest_DoubleWordAlignedAllocation_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6db7_f6db7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DoubleWordAlignedAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CppgcAllocationTest(),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                192,
            ),
            __Cr_unique_ptr_6db7_f6db7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CppgcAllocationTest_DoubleWordAlignedAllocation_Test>>(
                    TestFactoryImpl::<CppgcAllocationTest_DoubleWordAlignedAllocation_Test>::internal_new_4b57b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppgcAllocationTest_DoubleWordAlignedAllocation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppgcAllocationTest::dtor(this as *mut CppgcAllocationTest); }
}

pub const CppgcAllocationTest_DoubleWordAlignedAllocation_Test_TestBody_kAlignmentMask: usize = kDoubleWord - 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test {
    pub base: CppgcAllocationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test_vtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test),
    pub delete: unsafe fn(*mut CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test),
    pub SetUp: unsafe fn(*mut CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test),
    pub TearDown: unsafe fn(*mut CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test),
    pub TestBody: unsafe fn(*mut CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test),
    pub Setup: unsafe fn(
        *mut CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test_vtable {
        destroy: CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test::dtor,
        delete: |p0| unsafe {
            CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CppgcAllocationTest::ctor(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let gced = MakeGarbageCollected_LargeDoubleWordAligned(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"reinterpret_cast<uintptr_t>(gced) & kAlignmentMask".as_ptr(),
                &0,
                &(gced as usize & CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test_TestBody_kAlignmentMask),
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test_test_info_() {
    *CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_193a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LargeDoubleWordAlignedAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CppgcAllocationTest(),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                198,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                198,
            ),
            unique_ptr_193a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test>,
                >(TestFactoryImpl::<
                    CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test,
                >::internal_new_28c79());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppgcAllocationTest::dtor(this as *mut CppgcAllocationTest); }
}

pub const CppgcAllocationTest_LargeDoubleWordAlignedAllocation_Test_TestBody_kAlignmentMask: usize = kDoubleWord - 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test {
    pub base: CppgcAllocationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test_vtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test),
    pub delete: unsafe fn(*mut CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test),
    pub SetUp: unsafe fn(*mut CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test),
    pub TearDown: unsafe fn(*mut CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test),
    pub TestBody: unsafe fn(*mut CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test),
    pub Setup: unsafe fn(
        *mut CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test_vtable {
        destroy: CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test::dtor,
        delete: |p0| unsafe {
            CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CppgcAllocationTest::ctor(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // The address from which the next object can be allocated, i.e. the end of
        // |padding_object|, should not be double-word aligned. Allocate extra objects
        // to ensure padding in case payload start is 16-byte aligned.
        const { assert!((size_of::<HeapObjectHeader>() + size_of::<CustomPadding_16>()) % kDoubleWord == kWord) };
        let mut padding_object: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        if NormalPage::PayloadSize() % kDoubleWord == 0 {
            padding_object =
                MakeGarbageCollected_CustomPadding_16(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base))
                    as *mut rt::c_void;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"kWord".as_ptr(),
                    c"(reinterpret_cast<uintptr_t>(padding_object) + sizeof(PaddingObject)) & kAlignmentMask".as_ptr(),
                    kWord_.p(),
                    &((padding_object as usize).wrapping_add(size_of::<CustomPadding_16>())
                        & CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test_TestBody_kAlignmentMask),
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
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            219,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
        }
        let aligned_object = MakeGarbageCollected_AlignedCustomPadding_16(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"reinterpret_cast<uintptr_t>(aligned_object) & kAlignmentMask".as_ptr(),
                &0,
                &(aligned_object as usize
                    & CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test_TestBody_kAlignmentMask),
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        224,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        if !padding_object.is_null() {
            // Test only yielded a reliable result if objects are adjacent to each
            // other.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"reinterpret_cast<uintptr_t>(padding_object) + sizeof(PaddingObject) + sizeof(HeapObjectHeader)"
                        .as_ptr(),
                    c"reinterpret_cast<uintptr_t>(aligned_object)".as_ptr(),
                    &(padding_object as usize)
                        .wrapping_add(size_of::<CustomPadding_16>())
                        .wrapping_add(size_of::<HeapObjectHeader>()),
                    &(aligned_object as usize),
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
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            230,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                    return;
                }
            }
        }
    }
}

pub static CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test_test_info_() {
    *CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_17b9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AlignToDoubleWordFromUnaligned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CppgcAllocationTest(),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                205,
            ),
            unique_ptr_17b9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test>>(
                    TestFactoryImpl::<CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test>::internal_new_61c3a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppgcAllocationTest::dtor(this as *mut CppgcAllocationTest); }
}

pub const CppgcAllocationTest_AlignToDoubleWordFromUnaligned_Test_TestBody_kAlignmentMask: usize = kDoubleWord - 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_AlignToDoubleWordFromAligned_Test {
    pub base: CppgcAllocationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_AlignToDoubleWordFromAligned_Test_vtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTest_AlignToDoubleWordFromAligned_Test),
    pub delete: unsafe fn(*mut CppgcAllocationTest_AlignToDoubleWordFromAligned_Test),
    pub SetUp: unsafe fn(*mut CppgcAllocationTest_AlignToDoubleWordFromAligned_Test),
    pub TearDown: unsafe fn(*mut CppgcAllocationTest_AlignToDoubleWordFromAligned_Test),
    pub TestBody: unsafe fn(*mut CppgcAllocationTest_AlignToDoubleWordFromAligned_Test),
    pub Setup: unsafe fn(
        *mut CppgcAllocationTest_AlignToDoubleWordFromAligned_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CppgcAllocationTest_AlignToDoubleWordFromAligned_Test_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTest_AlignToDoubleWordFromAligned_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTest_AlignToDoubleWordFromAligned_Test_vtable {
        destroy: CppgcAllocationTest_AlignToDoubleWordFromAligned_Test::dtor,
        delete: |p0| unsafe {
            CppgcAllocationTest_AlignToDoubleWordFromAligned_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CppgcAllocationTest_AlignToDoubleWordFromAligned_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CppgcAllocationTest_AlignToDoubleWordFromAligned_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CppgcAllocationTest::ctor(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CppgcAllocationTest_AlignToDoubleWordFromAligned_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // The address from which the next object can be allocated, i.e. the end of
        // |padding_object|, should be double-word aligned. Allocate extra objects to
        // ensure padding in case payload start is 8-byte aligned.
        const { assert!((size_of::<HeapObjectHeader>() + size_of::<CustomPadding_16>()) % kDoubleWord == kWord) };
        let mut padding_object: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        if NormalPage::PayloadSize() % kDoubleWord == kWord {
            padding_object =
                MakeGarbageCollected_CustomPadding_16(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base))
                    as *mut rt::c_void;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"(reinterpret_cast<uintptr_t>(padding_object) + sizeof(PaddingObject)) & kAlignmentMask".as_ptr(),
                    &0,
                    &((padding_object as usize).wrapping_add(size_of::<CustomPadding_16>())
                        & CppgcAllocationTest_AlignToDoubleWordFromAligned_Test_TestBody_kAlignmentMask),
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
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            248,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
        }
        let aligned_object = MakeGarbageCollected_AlignedCustomPadding_16(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"reinterpret_cast<uintptr_t>(aligned_object) & kAlignmentMask".as_ptr(),
                &0,
                &(aligned_object as usize
                    & CppgcAllocationTest_AlignToDoubleWordFromAligned_Test_TestBody_kAlignmentMask),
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        253,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        if !padding_object.is_null() {
            // Test only yielded a reliable result if objects are adjacent to each
            // other.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(&raw mut gtest_ar, c"reinterpret_cast<uintptr_t>(padding_object) + sizeof(PaddingObject) + 2 * sizeof(HeapObjectHeader)".as_ptr(), c"reinterpret_cast<uintptr_t>(aligned_object)".as_ptr(), &(padding_object as usize).wrapping_add(size_of::<CustomPadding_16>()).wrapping_add(2 * size_of::<HeapObjectHeader>()), &(aligned_object as usize));
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            259,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                    return;
                }
            }
        }
    }
}

pub static CppgcAllocationTest_AlignToDoubleWordFromAligned_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CppgcAllocationTest_AlignToDoubleWordFromAligned_Test_test_info_() {
    *CppgcAllocationTest_AlignToDoubleWordFromAligned_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3df3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AlignToDoubleWordFromAligned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CppgcAllocationTest(),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_3df3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CppgcAllocationTest_AlignToDoubleWordFromAligned_Test>>(
                    TestFactoryImpl::<CppgcAllocationTest_AlignToDoubleWordFromAligned_Test>::internal_new_6cec9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppgcAllocationTest_AlignToDoubleWordFromAligned_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppgcAllocationTest::dtor(this as *mut CppgcAllocationTest); }
}

pub const CppgcAllocationTest_AlignToDoubleWordFromAligned_Test_TestBody_kAlignmentMask: usize = kDoubleWord - 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocationSampler {
    pub base: AllocationSampler,
    pub sample_interval: usize,
    pub allocations: __Cr_vector_Allocation_f5873,
    pub freed: vector_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocationSampler_vtable {
    pub destroy: unsafe fn(*mut TestAllocationSampler),
    pub delete: unsafe fn(*mut TestAllocationSampler),
    pub GetSampleInterval: unsafe fn(*const TestAllocationSampler) -> usize,
    pub OnAllocated: unsafe fn(*mut TestAllocationSampler, *mut rt::c_void, usize) -> bool,
    pub OnFreed: unsafe fn(*mut TestAllocationSampler, *mut rt::c_void),
    pub OnMove: unsafe fn(*mut TestAllocationSampler, *mut rt::c_void, *mut rt::c_void, usize) -> bool,
}

impl rt::Destroy for TestAllocationSampler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestAllocationSampler) { TestAllocationSampler::dtor(this) }
}

pub static TestAllocationSampler_VTABLE: rt::Const<(rt::VTable<TestAllocationSampler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestAllocationSampler_vtable {
            destroy: TestAllocationSampler::dtor,
            delete: |p0| unsafe {
                TestAllocationSampler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetSampleInterval: TestAllocationSampler::GetSampleInterval,
            OnAllocated: TestAllocationSampler::OnAllocated,
            OnFreed: TestAllocationSampler::OnFreed,
            OnMove: TestAllocationSampler::OnMove,
        },
    },));

impl TestAllocationSampler {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: AllocationSampler::new(),
            sample_interval: 0,
            allocations: __Cr_vector_Allocation_f5873::new(),
            freed: vector_void_ptr::new(),
        };
        this.base.vptr = &raw const TestAllocationSampler_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TestAllocationSampler_VTABLE.0.0.slots as *const rt::Table;
        vector_void_ptr::__Cr_dtor_6810b(&raw mut (*this).freed);
        __Cr_vector_Allocation_f5873::__Cr_dtor_6810b(&raw mut (*this).allocations);
        AllocationSampler::dtor(this as *mut AllocationSampler);
    }

    #[inline]
    pub unsafe fn GetSampleInterval(this: *const Self) -> usize { (*this).sample_interval }

    #[inline]
    pub unsafe fn OnAllocated(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        __Cr_vector_Allocation_f5873::__Cr_push_back_T_780bf(
            &raw mut (*this).allocations,
            TestAllocationSampler_Allocation { address, size },
        );
        true
    }

    #[inline]
    pub unsafe fn OnFreed(this: *mut Self, address: *mut rt::c_void) {
        vector_void_ptr::__Cr_push_back_T_7444b(&raw mut (*this).freed, address);
    }

    #[inline]
    pub unsafe fn OnMove(this: *mut Self, from: *mut rt::c_void, to: *mut rt::c_void, size: usize) -> bool {
        Self::OnFreed(this, from);
        Self::OnAllocated(this, to, size)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocationSampler_Allocation {
    pub address: *mut rt::c_void,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SampledObject {
    pub data: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeSampledObject {
    pub data: [i8; kLargeObjectSizeThreshold + 1024],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_AllocationSampler_Test {
    pub base: CppgcAllocationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_AllocationSampler_Test_vtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTest_AllocationSampler_Test),
    pub delete: unsafe fn(*mut CppgcAllocationTest_AllocationSampler_Test),
    pub SetUp: unsafe fn(*mut CppgcAllocationTest_AllocationSampler_Test),
    pub TearDown: unsafe fn(*mut CppgcAllocationTest_AllocationSampler_Test),
    pub TestBody: unsafe fn(*mut CppgcAllocationTest_AllocationSampler_Test),
    pub Setup: unsafe fn(*mut CppgcAllocationTest_AllocationSampler_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CppgcAllocationTest_AllocationSampler_Test_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTest_AllocationSampler_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTest_AllocationSampler_Test_vtable {
        destroy: CppgcAllocationTest_AllocationSampler_Test::dtor,
        delete: |p0| unsafe {
            CppgcAllocationTest_AllocationSampler_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CppgcAllocationTest_AllocationSampler_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CppgcAllocationTest_AllocationSampler_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CppgcAllocationTest::ctor(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CppgcAllocationTest_AllocationSampler_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut sampler = TestAllocationSampler::new();
        let _sampler = rt::guard(&raw mut sampler);
        sampler.sample_interval = 1024; // Clamp LAB to 1KB.
        let mut platform = make_shared_TestPlatform_0();
        let _platform = rt::guard(&raw mut platform);
        let mut options = Heap_HeapOptions::new();
        let _options = rt::guard(&raw mut options);
        options.allocation_sampler = &raw mut sampler as *mut AllocationSampler;
        let mut heap = crate::include::cppgc::heap::Heap::Create(
            <shared_ptr<Platform>>::new_TestPlatform_0(platform),
            &mut rt::scoped(Heap_HeapOptions::new_HeapOptions_ref(&raw mut options)).0,
        );
        let _heap = rt::guard(&raw mut heap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"sampler.allocations.size()".as_ptr(),
                &0,
                &__Cr_vector_Allocation_f5873::size(&raw const sampler.allocations),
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        307,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Allocate an object in regular space, which triggers a clamped LAB refill
        // and samples the object crossing the LAB boundary.
        let obj1 =
            MakeGarbageCollected_SampledObject(crate::include::cppgc::heap::Heap::GetAllocationHandle(heap.op_arrow()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_819db::<SampledObject>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"obj1".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const obj1,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        312,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_usize_u32(
                &raw mut gtest_ar,
                c"sampler.allocations.size()".as_ptr(),
                c"1u".as_ptr(),
                &__Cr_vector_Allocation_f5873::size(&raw const sampler.allocations),
                &1,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        313,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3e249::<SampledObject>(
                &raw mut gtest_ar,
                c"obj1".as_ptr(),
                c"sampler.allocations[0].address".as_ptr(),
                &raw const obj1,
                &raw const (*__Cr_vector_Allocation_f5873::op_index(&raw mut sampler.allocations, 0)).address,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        314,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"sizeof(SampledObject) + sizeof(HeapObjectHeader)".as_ptr(),
                c"sampler.allocations[0].size".as_ptr(),
                &(size_of::<SampledObject>() + size_of::<HeapObjectHeader>()),
                &raw const (*__Cr_vector_Allocation_f5873::op_index(&raw mut sampler.allocations, 0)).size,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        316,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        // Allocate a large object (> kLargeObjectSizeThreshold).
        let prev_allocations = __Cr_vector_Allocation_f5873::size(&raw const sampler.allocations);
        let large_obj = MakeGarbageCollected_LargeSampledObject(
            crate::include::cppgc::heap::Heap::GetAllocationHandle(heap.op_arrow()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_819db::<LargeSampledObject>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"large_obj".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const large_obj,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        322,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"sampler.allocations.size()".as_ptr(),
                c"prev_allocations + 1".as_ptr(),
                &__Cr_vector_Allocation_f5873::size(&raw const sampler.allocations),
                &prev_allocations.wrapping_add(1),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        323,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3e249::<LargeSampledObject>(
                &raw mut gtest_ar,
                c"large_obj".as_ptr(),
                c"sampler.allocations.back().address".as_ptr(),
                &raw const large_obj,
                &raw const (*__Cr_vector_Allocation_f5873::back(&raw mut sampler.allocations)).address,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        324,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"sizeof(LargeSampledObject) + sizeof(HeapObjectHeader)".as_ptr(),
                c"sampler.allocations.back().size".as_ptr(),
                &(size_of::<LargeSampledObject>() + size_of::<HeapObjectHeader>()),
                &raw const (*__Cr_vector_Allocation_f5873::back(&raw mut sampler.allocations)).size,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        326,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        // Allocate a large object that is kept alive through GC.
        rt::local!(surviving_obj, BasicPersistent<LargeSampledObject, StrongPersistentPolicy>);
        BasicPersistent::<LargeSampledObject, StrongPersistentPolicy>::ctor_LargeSampledObject_ptr(
            surviving_obj,
            MakeGarbageCollected_LargeSampledObject(crate::include::cppgc::heap::Heap::GetAllocationHandle(
                heap.op_arrow(),
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9baeb.p() }),
        );
        let _surviving_obj = rt::guard(surviving_obj);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_20eb(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"surviving_obj".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                surviving_obj,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        331,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3e249::<LargeSampledObject>(
                &raw mut gtest_ar,
                c"surviving_obj.Get()".as_ptr(),
                c"sampler.allocations.back().address".as_ptr(),
                &BasicPersistent::<LargeSampledObject, StrongPersistentPolicy>::internal_Get_const_4bcfd(surviving_obj),
                &raw const (*__Cr_vector_Allocation_f5873::back(&raw mut sampler.allocations)).address,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        332,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        // Trigger GC to verify unreachable objects notify OnFreed, while reachable
        // objects remain alive.
        crate::include::cppgc::heap::Heap::ForceGarbageCollectionSlow(
            heap.op_arrow(),
            c"Testing".as_ptr(),
            c"Testing".as_ptr(),
            embedder_stack_state::kNoHeapPointers,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!__Cr_op_eq_T_T_bc68b::<*mut rt::c_void>(
                    find___wrap_iter_void_ptr_ptr::<SampledObject>(
                        vector_void_ptr::begin(&raw mut sampler.freed),
                        vector_void_ptr::end(&raw mut sampler.freed),
                        &raw const obj1,
                    ),
                    vector_void_ptr::end(&raw mut sampler.freed),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_37, basic_string<i8>);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        339,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_37.p(),
                                &raw const gtest_are_.assertion_result,
                                c"std::find(sampler.freed.begin(), sampler.freed.end(), obj1) != sampler.freed.end()"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_37.live()
                        }),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!__Cr_op_eq_T_T_bc68b::<*mut rt::c_void>(
                    find___wrap_iter_void_ptr_ptr::<LargeSampledObject>(
                        vector_void_ptr::begin(&raw mut sampler.freed),
                        vector_void_ptr::end(&raw mut sampler.freed),
                        &raw const large_obj,
                    ),
                    vector_void_ptr::end(&raw mut sampler.freed),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_41, basic_string<i8>);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        341,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_41.p(), &raw const gtest_are_.assertion_result, c"std::find(sampler.freed.begin(), sampler.freed.end(), large_obj) != sampler.freed.end()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_41.live()
                        }),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(__Cr_op_eq_T_T_bc68b::<*mut rt::c_void>(
                    find___wrap_iter_void_ptr_ptr::<LargeSampledObject>(
                        vector_void_ptr::begin(&raw mut sampler.freed),
                        vector_void_ptr::end(&raw mut sampler.freed),
                        &BasicPersistent::<LargeSampledObject, StrongPersistentPolicy>::internal_Get_const_4bcfd(
                            surviving_obj,
                        ),
                    ),
                    vector_void_ptr::end(&raw mut sampler.freed),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_45, basic_string<i8>);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        343,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_45.p(), &raw const gtest_are_.assertion_result, c"std::find(sampler.freed.begin(), sampler.freed.end(), surviving_obj.Get()) == sampler.freed.end()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_45.live()
                        }),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        // Clear root and trigger second GC. The object should now be freed.
        let surviving_address =
            BasicPersistent::<LargeSampledObject, StrongPersistentPolicy>::internal_Get_const_4bcfd(surviving_obj)
                as *mut rt::c_void;
        BasicPersistent::<LargeSampledObject, StrongPersistentPolicy>::internal_Clear_c443d(surviving_obj);
        crate::include::cppgc::heap::Heap::ForceGarbageCollectionSlow(
            heap.op_arrow(),
            c"Testing".as_ptr(),
            c"Testing".as_ptr(),
            embedder_stack_state::kNoHeapPointers,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!__Cr_op_eq_T_T_bc68b::<*mut rt::c_void>(
                    __Cr_find_T_T_T_232_a6d55::<rt::c_void>(
                        vector_void_ptr::begin(&raw mut sampler.freed),
                        vector_void_ptr::end(&raw mut sampler.freed),
                        &raw const surviving_address,
                    ),
                    vector_void_ptr::end(&raw mut sampler.freed),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_49, basic_string<i8>);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        351,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_49.p(), &raw const gtest_are_.assertion_result, c"std::find(sampler.freed.begin(), sampler.freed.end(), surviving_address) != sampler.freed.end()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_49.live()
                        }),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        // Explicitly freeing a sampled object should immediately notify OnFreed and
        // remove it from tracked objects.
        let explicitly_freed_obj = MakeGarbageCollected_LargeSampledObject(
            crate::include::cppgc::heap::Heap::GetAllocationHandle(heap.op_arrow()),
        );
        let explicitly_freed_address = explicitly_freed_obj as *mut rt::c_void;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_void_ptr_void_ptr(
                &raw mut gtest_ar,
                c"explicitly_freed_address".as_ptr(),
                c"sampler.allocations.back().address".as_ptr(),
                &raw const explicitly_freed_address,
                &raw const (*__Cr_vector_Allocation_f5873::back(&raw mut sampler.allocations)).address,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        358,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
        vector_void_ptr::__Cr_clear_b473f(&raw mut sampler.freed);
        FreeUnreferencedObject::<LargeSampledObject>(
            crate::include::cppgc::heap::Heap::GetHeapHandle(heap.op_arrow()),
            explicitly_freed_obj,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"std::count(sampler.freed.begin(), sampler.freed.end(), explicitly_freed_address)".as_ptr(),
                &1,
                &count_e374(
                    vector_void_ptr::begin(&raw mut sampler.freed),
                    vector_void_ptr::end(&raw mut sampler.freed),
                    &raw const explicitly_freed_address,
                ),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        vector_void_ptr::__Cr_clear_b473f(&raw mut sampler.freed);
        crate::include::cppgc::heap::Heap::ForceGarbageCollectionSlow(
            heap.op_arrow(),
            c"Testing".as_ptr(),
            c"Testing".as_ptr(),
            embedder_stack_state::kNoHeapPointers,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_void_ptr::empty(&raw const sampler.freed)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_56, Message);
                    rt::temp!(t_59, basic_string<i8>);
                    rt::temp!(t_58, AssertHelper);
                    Message::ctor(t_56.p());
                    let a_57 = t_56.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_58.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        366,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_59.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sampler.freed.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_59.live()
                        }),
                    );
                    AssertHelper::op_assign(t_58.live(), a_57);
                }
            }
        }
        // Allocate an object that stays alive until heap destruction.
        rt::local!(teardown_obj, BasicPersistent<LargeSampledObject, StrongPersistentPolicy>);
        BasicPersistent::<LargeSampledObject, StrongPersistentPolicy>::ctor_LargeSampledObject_ptr(
            teardown_obj,
            MakeGarbageCollected_LargeSampledObject(crate::include::cppgc::heap::Heap::GetAllocationHandle(
                heap.op_arrow(),
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fc08e.p() }),
        );
        let _teardown_obj = rt::guard(teardown_obj);
        let teardown_address =
            BasicPersistent::<LargeSampledObject, StrongPersistentPolicy>::internal_Get_const_4bcfd(teardown_obj)
                as *mut rt::c_void;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(__Cr_op_eq_T_T_bc68b::<*mut rt::c_void>(
                    __Cr_find_T_T_T_232_a6d55::<rt::c_void>(
                        vector_void_ptr::begin(&raw mut sampler.freed),
                        vector_void_ptr::end(&raw mut sampler.freed),
                        &raw const teardown_address,
                    ),
                    vector_void_ptr::end(&raw mut sampler.freed),
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_60, Message);
                    rt::temp!(t_63, basic_string<i8>);
                    rt::temp!(t_62, AssertHelper);
                    Message::ctor(t_60.p());
                    let a_61 = t_60.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_62.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        373,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_63.p(), &raw const gtest_are_.assertion_result, c"std::find(sampler.freed.begin(), sampler.freed.end(), teardown_address) == sampler.freed.end()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_63.live()
                        }),
                    );
                    AssertHelper::op_assign(t_62.live(), a_61);
                }
            }
        }
        // Destroy the heap. Remaining sampled objects should notify OnFreed.
        __Cr_unique_ptr_Heap_f7447::__Cr_reset_Heap_ptr_b79c7(
            &raw mut heap,
            std::ptr::null_mut::<crate::include::cppgc::heap::Heap>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!__Cr_op_eq_T_T_bc68b::<*mut rt::c_void>(
                    __Cr_find_T_T_T_232_a6d55::<rt::c_void>(
                        vector_void_ptr::begin(&raw mut sampler.freed),
                        vector_void_ptr::end(&raw mut sampler.freed),
                        &raw const teardown_address,
                    ),
                    vector_void_ptr::end(&raw mut sampler.freed),
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_67, basic_string<i8>);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        378,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_67.p(), &raw const gtest_are_.assertion_result, c"std::find(sampler.freed.begin(), sampler.freed.end(), teardown_address) != sampler.freed.end()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_67.live()
                        }),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
    }
}

pub static CppgcAllocationTest_AllocationSampler_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CppgcAllocationTest_AllocationSampler_Test_test_info_() {
    *CppgcAllocationTest_AllocationSampler_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1e79_e1e79);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocationSampler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CppgcAllocationTest(),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                299,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                299,
            ),
            __Cr_unique_ptr_1e79_e1e79::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CppgcAllocationTest_AllocationSampler_Test>>(
                    TestFactoryImpl::<CppgcAllocationTest_AllocationSampler_Test>::internal_new_30c01(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppgcAllocationTest_AllocationSampler_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppgcAllocationTest::dtor(this as *mut CppgcAllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test {
    pub base: CppgcAllocationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_vtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test),
    pub delete: unsafe fn(*mut CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test),
    pub SetUp: unsafe fn(*mut CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test),
    pub TearDown: unsafe fn(*mut CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test),
    pub TestBody: unsafe fn(*mut CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test),
    pub Setup: unsafe fn(
        *mut CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_vtable {
        destroy: CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test::dtor,
        delete: |p0| unsafe {
            CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CppgcAllocationTest::ctor(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut sampler = TestAllocationSampler::new();
        let _sampler = rt::guard(&raw mut sampler);
        sampler.sample_interval = 1024;
        let mut platform = make_shared_TestPlatform_0();
        let _platform = rt::guard(&raw mut platform);
        let mut options = Heap_HeapOptions::new();
        let _options = rt::guard(&raw mut options);
        options.allocation_sampler = &raw mut sampler as *mut AllocationSampler;
        let mut heap = crate::include::cppgc::heap::Heap::Create(
            <shared_ptr<Platform>>::new_TestPlatform_0(platform),
            &mut rt::scoped(Heap_HeapOptions::new_HeapOptions_ref(&raw mut options)).0,
        );
        let _heap = rt::guard(&raw mut heap);
        // Allocating an object in normal space larger than sample_interval should
        // succeed without infinite recursion or crashing, and clamp LAB
        // appropriately.
        let obj = MakeGarbageCollected_LargeNormalObject(crate::include::cppgc::heap::Heap::GetAllocationHandle(
            heap.op_arrow(),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_819db::<
                CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject,
            >(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"obj".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const obj,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        399,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_usize_u32(
                &raw mut gtest_ar,
                c"sampler.allocations.size()".as_ptr(),
                c"1u".as_ptr(),
                &__Cr_vector_Allocation_f5873::size(&raw const sampler.allocations),
                &1,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        400,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3e249::<
                CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject,
            >(
                &raw mut gtest_ar,
                c"obj".as_ptr(),
                c"sampler.allocations.back().address".as_ptr(),
                &raw const obj,
                &raw const (*__Cr_vector_Allocation_f5873::back(&raw mut sampler.allocations)).address,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        401,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_test_info_() {
    *CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e1bb_7e1bb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocationSamplerObjectLargerThanSampleInterval".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CppgcAllocationTest(),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                381,
            ),
            __Cr_unique_ptr_e1bb_7e1bb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test>,
                >(TestFactoryImpl::<
                    CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test,
                >::internal_new_2da03());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppgcAllocationTest::dtor(this as *mut CppgcAllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject {
    pub data: [i8; 2048],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableCustomSpaceForSampler {
    pub base: CustomSpace<CompactableCustomSpaceForSampler>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableCustomSpaceForSampler_vtable {
    pub destroy: unsafe fn(*mut CompactableCustomSpaceForSampler),
    pub delete: unsafe fn(*mut CompactableCustomSpaceForSampler),
    pub GetCustomSpaceIndex: unsafe fn(*const CompactableCustomSpaceForSampler) -> CustomSpaceIndex,
    pub IsCompactable: unsafe fn(*const CompactableCustomSpaceForSampler) -> bool,
}

pub static CompactableCustomSpaceForSampler_VTABLE: rt::Const<(rt::VTable<CompactableCustomSpaceForSampler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompactableCustomSpaceForSampler_vtable {
            destroy: CompactableCustomSpaceForSampler::dtor,
            delete: |p0| unsafe {
                CompactableCustomSpaceForSampler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCustomSpaceIndex: |p0| unsafe {
                CustomSpace::<CompactableCustomSpaceForSampler>::cppgc_GetCustomSpaceIndex_const_127ae(
                    p0 as *const CustomSpace<CompactableCustomSpaceForSampler>,
                )
            },
            IsCompactable: |p0| unsafe {
                CustomSpace::<CompactableCustomSpaceForSampler>::cppgc_IsCompactable_const_fb906(
                    p0 as *const CustomSpace<CompactableCustomSpaceForSampler>,
                )
            },
        },
    },));

impl CompactableCustomSpaceForSampler {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::cppgc_new_5cbda() };
        this.base.base.vptr = &raw const CompactableCustomSpaceForSampler_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CustomSpace::<Self>::cppgc_dtor_d1347(this as *mut CustomSpace<Self>); }

    pub const kSpaceIndex: CustomSpaceIndex = CustomSpaceIndex { value: 0 };

    pub const kSupportsCompaction: bool = true;
}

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
    pub objects: [BasicMember_f489; 2],
}

impl MovableSampledHolder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocation_handle: *mut AllocationHandle) {
        (*this).objects = [BasicMember_f489::internal_new_484ef(), BasicMember_f489::internal_new_484ef()];
        BasicMember_f489::internal_op_assign_T_4d667(
            &raw mut (*this).objects[0],
            MakeGarbageCollected_MovableSampledGCed(allocation_handle),
        );
        BasicMember_f489::internal_op_assign_T_4d667(
            &raw mut (*this).objects[1],
            MakeGarbageCollected_MovableSampledGCed(allocation_handle),
        );
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        for i in 0..2i32 {
            Visitor::Trace_MovableSampledGCed(
                visitor,
                (&raw const (*this).objects as *const BasicMember_f489).offset(i as isize),
            );
            Visitor::RegisterMovableReference::<MovableSampledGCed>(
                visitor,
                BasicMember_f489::GetSlotForTesting(
                    (&raw const (*this).objects as *const BasicMember_f489).offset(i as isize),
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_AllocationSamplerCompaction_Test {
    pub base: CppgcAllocationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest_AllocationSamplerCompaction_Test_vtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTest_AllocationSamplerCompaction_Test),
    pub delete: unsafe fn(*mut CppgcAllocationTest_AllocationSamplerCompaction_Test),
    pub SetUp: unsafe fn(*mut CppgcAllocationTest_AllocationSamplerCompaction_Test),
    pub TearDown: unsafe fn(*mut CppgcAllocationTest_AllocationSamplerCompaction_Test),
    pub TestBody: unsafe fn(*mut CppgcAllocationTest_AllocationSamplerCompaction_Test),
    pub Setup:
        unsafe fn(*mut CppgcAllocationTest_AllocationSamplerCompaction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CppgcAllocationTest_AllocationSamplerCompaction_Test_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTest_AllocationSamplerCompaction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppgcAllocationTest_AllocationSamplerCompaction_Test_vtable {
        destroy: CppgcAllocationTest_AllocationSamplerCompaction_Test::dtor,
        delete: |p0| unsafe {
            CppgcAllocationTest_AllocationSamplerCompaction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CppgcAllocationTest_AllocationSamplerCompaction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CppgcAllocationTest_AllocationSamplerCompaction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CppgcAllocationTest::ctor(this as *mut CppgcAllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const CppgcAllocationTest_AllocationSamplerCompaction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut sampler = TestAllocationSampler::new();
        let _sampler = rt::guard(&raw mut sampler);
        sampler.sample_interval = size_of::<MovableSampledGCed>();
        let mut platform = make_shared_TestPlatform_0();
        let _platform = rt::guard(&raw mut platform);
        let mut options = Heap_HeapOptions::new();
        let _options = rt::guard(&raw mut options);
        options.allocation_sampler = &raw mut sampler as *mut AllocationSampler;
        vector_unique_ptr_CustomSpaceBase::emplace_back_4ad0(
            &raw mut options.custom_spaces,
            &mut rt::scoped(make_unique_T_712::<CompactableCustomSpaceForSampler>(
                CompactableCustomSpaceForSampler::new(),
            ))
            .0,
        );
        let mut heap = crate::include::cppgc::heap::Heap::Create(
            <shared_ptr<Platform>>::new_TestPlatform_0(platform),
            &mut rt::scoped(Heap_HeapOptions::new_HeapOptions_ref(&raw mut options)).0,
        );
        let _heap = rt::guard(&raw mut heap);
        rt::local!(holder, BasicPersistent<MovableSampledHolder, StrongPersistentPolicy>);
        BasicPersistent::<MovableSampledHolder, StrongPersistentPolicy>::ctor_MovableSampledHolder_ptr(
            holder,
            MakeGarbageCollected_8ff2(
                crate::include::cppgc::heap::Heap::GetAllocationHandle(heap.op_arrow()),
                crate::include::cppgc::heap::Heap::GetAllocationHandle(heap.op_arrow()),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a393e.p() }),
        );
        let _holder = rt::guard(holder);
        let first_address = BasicMember_f489::internal_Get_const_669eb(
            &raw const (*BasicPersistent::<MovableSampledHolder, StrongPersistentPolicy>::op_arrow(holder)).objects[0],
        ) as *mut rt::c_void;
        let original_address = BasicMember_f489::internal_Get_const_669eb(
            &raw const (*BasicPersistent::<MovableSampledHolder, StrongPersistentPolicy>::op_arrow(holder)).objects[1],
        ) as *mut rt::c_void;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_void_ptr(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"original_address".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const original_address,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        456,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_void_ptr_void_ptr(
                &raw mut gtest_ar,
                c"first_address".as_ptr(),
                c"original_address".as_ptr(),
                &raw const first_address,
                &raw const original_address,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        457,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_void_ptr_void_ptr(
                &raw mut gtest_ar,
                c"original_address".as_ptr(),
                c"sampler.allocations.back().address".as_ptr(),
                &raw const original_address,
                &raw const (*__Cr_vector_Allocation_f5873::back(&raw mut sampler.allocations)).address,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        458,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        let expected_size = (*__Cr_vector_Allocation_f5873::back(&raw mut sampler.allocations)).size;
        // Start incremental GC with compaction enabled, free objects[0], and compact
        // so that objects[1] is relocated to objects[0]'s former address.
        let internal_heap = Heap::internal_From_Heap_ptr_ec67b(heap.get());
        let compactor = HeapBase::compactor(internal_heap as *mut HeapBase);
        Compactor::EnableForNextGCForTesting(compactor);
        Compactor::InitializeIfShouldCompact(
            compactor,
            heap_marking_type::kIncremental,
            embedder_stack_state::kNoHeapPointers,
        );
        Heap::StartIncrementalGarbageCollection(internal_heap, GCConfig::PreciseIncrementalConfig());
        BasicMember_f489::internal_op_assign_mutrtcvoid_72015(
            &raw mut (*BasicPersistent::<MovableSampledHolder, StrongPersistentPolicy>::op_arrow(holder)).objects[0],
            std::ptr::null_mut::<rt::c_void>(),
        );
        MarkerBase::FinishMarking(
            HeapBase::marker(internal_heap as *const HeapBase),
            embedder_stack_state::kNoHeapPointers,
        );
        unique_ptr_MarkerBase::reset_MarkerBase_ptr(
            HeapBase::GetMarkerRefForTesting(internal_heap as *mut HeapBase),
            std::ptr::null_mut::<MarkerBase>(),
        );
        HeapBase::FilterSampledObjects(internal_heap as *mut HeapBase);
        let compactable_space_handling = Compactor::CompactSpacesIfEnabled(compactor);
        Sweeper::Start(
            HeapBase::sweeper(internal_heap as *mut HeapBase),
            SweepingConfig {
                sweeping_type: heap_sweeping_type::kAtomic,
                compactable_space_handling,
                free_memory_handling: free_memory_handling::kRetainMemory,
            },
        );
        Sweeper::FinishIfRunning(HeapBase::sweeper(internal_heap as *mut HeapBase));
        let current_address = BasicMember_f489::internal_Get_const_669eb(
            &raw const (*BasicPersistent::<MovableSampledHolder, StrongPersistentPolicy>::op_arrow(holder)).objects[1],
        ) as *mut rt::c_void;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_void_ptr_void_ptr(
                &raw mut gtest_ar,
                c"current_address".as_ptr(),
                c"original_address".as_ptr(),
                &raw const current_address,
                &raw const original_address,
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
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        480,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_void_ptr_void_ptr(
                &raw mut gtest_ar,
                c"current_address".as_ptr(),
                c"first_address".as_ptr(),
                &raw const current_address,
                &raw const first_address,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        481,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!__Cr_op_eq_T_T_bc68b::<*mut rt::c_void>(
                    __Cr_find_T_T_T_232_a6d55::<rt::c_void>(
                        vector_void_ptr::begin(&raw mut sampler.freed),
                        vector_void_ptr::end(&raw mut sampler.freed),
                        &raw const original_address,
                    ),
                    vector_void_ptr::end(&raw mut sampler.freed),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        483,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_19.p(), &raw const gtest_are_.assertion_result, c"std::find(sampler.freed.begin(), sampler.freed.end(), original_address) != sampler.freed.end()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_void_ptr_void_ptr(
                &raw mut gtest_ar,
                c"current_address".as_ptr(),
                c"sampler.allocations.back().address".as_ptr(),
                &raw const current_address,
                &raw const (*__Cr_vector_Allocation_f5873::back(&raw mut sampler.allocations)).address,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        484,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_size".as_ptr(),
                c"sampler.allocations.back().size".as_ptr(),
                &raw const expected_size,
                &raw const (*__Cr_vector_Allocation_f5873::back(&raw mut sampler.allocations)).size,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                        485,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        // Clear root and trigger GC. The object at its relocated address should now
        // be freed.
        vector_void_ptr::__Cr_clear_b473f(&raw mut sampler.freed);
        BasicPersistent::<MovableSampledHolder, StrongPersistentPolicy>::internal_Clear_c443d(holder);
        crate::include::cppgc::heap::Heap::ForceGarbageCollectionSlow(
            heap.op_arrow(),
            c"Testing".as_ptr(),
            c"Testing".as_ptr(),
            embedder_stack_state::kNoHeapPointers,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!__Cr_op_eq_T_T_bc68b::<*mut rt::c_void>(
                    __Cr_find_T_T_T_232_a6d55::<rt::c_void>(
                        vector_void_ptr::begin(&raw mut sampler.freed),
                        vector_void_ptr::end(&raw mut sampler.freed),
                        &raw const current_address,
                    ),
                    vector_void_ptr::end(&raw mut sampler.freed),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_29, basic_string<i8>);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        494,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_29.p(), &raw const gtest_are_.assertion_result, c"std::find(sampler.freed.begin(), sampler.freed.end(), current_address) != sampler.freed.end()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_29.live()
                        }),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
    }
}

pub static CppgcAllocationTest_AllocationSamplerCompaction_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CppgcAllocationTest_AllocationSamplerCompaction_Test_test_info_() {
    *CppgcAllocationTest_AllocationSamplerCompaction_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_609f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CppgcAllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocationSamplerCompaction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CppgcAllocationTest(),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                441,
            ),
            SuiteApiResolver::<CppgcAllocationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc".as_ptr(),
                441,
            ),
            unique_ptr_609f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CppgcAllocationTest_AllocationSamplerCompaction_Test>>(
                    TestFactoryImpl::<CppgcAllocationTest_AllocationSamplerCompaction_Test>::internal_new_cdd4a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppgcAllocationTest_AllocationSamplerCompaction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppgcAllocationTest::dtor(this as *mut CppgcAllocationTest); }
}
