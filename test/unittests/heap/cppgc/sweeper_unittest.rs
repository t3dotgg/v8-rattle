// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/sweeper-unittest.cc

use crate::include::cppgc::common::embedder_stack_state;
use crate::include::cppgc::cross_thread_persistent::{
    BasicCrossThreadPersistent_GCed_1_1c30, BasicCrossThreadPersistent_GCed_1_85ff,
};
use crate::include::cppgc::default_platform::DefaultPlatform;
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::heap::{Heap_HeapOptions, heap_marking_type, heap_sweeping_type};
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, WeakCrossThreadPersistentPolicy,
};
use crate::include::cppgc::persistent::{
    BasicPersistent_GCed_240_StrongPersistentPolicy, BasicPersistent_GCed_256_StrongPersistentPolicy,
};
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_platform::PageAllocator_vtable;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_a6d55;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_51f7_851f7, __Cr_unique_ptr_Heap_f7447, make_unique_T_712, unique_ptr_09a8, unique_ptr_467f,
    unique_ptr_4c15, unique_ptr_4dc7, unique_ptr_6b14, unique_ptr_6c20, unique_ptr_6fa6, unique_ptr_9267,
    unique_ptr_a035, unique_ptr_b747, unique_ptr_b812, unique_ptr_be1f, unique_ptr_be45, unique_ptr_d6c7,
    unique_ptr_e689, unique_ptr_e6f8,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_8f3c;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::macros::{RoundDown_usize, RoundUp_usize};
use crate::src::heap::cppgc_internal::free_list::{FreeList, FreeList_Block};
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{
    GCConfig, SweepingConfig, collection_type, free_memory_handling, marking_config_is_forced_gc,
    sweeping_config_compactable_space_handling,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::object_view::ObjectView;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_GCInDestructor_Heap_ptr_ref, MakeGarbageCollected_GCed_240, MakeGarbageCollected_GCed_256,
    MakeGarbageCollected_ce3b, cppgc_MakeGarbageCollected_GCed_128_AllocationHandle_ref_336_4040b,
    cppgc_MakeGarbageCollected_GCed_131072_AllocationHandle_ref_336_10a50,
    cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_84f10,
    cppgc_MakeGarbageCollected_GCed_32_AllocationHandle_ref_336_059ab,
    cppgc_MakeGarbageCollected_GCed_64_AllocationHandle_ref_336_c0da9,
    cppgc_MakeGarbageCollected_GCed_8_AllocationHandle_ref_336_6cd51,
    cppgc_MakeGarbageCollected_Holder_AllocationHandle_ref_336_ff47f,
};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_028f3, __Cr_source_location___impl_value_0743a,
    __Cr_source_location___impl_value_09387, __Cr_source_location___impl_value_1b023,
    __Cr_source_location___impl_value_31f0b, __Cr_source_location___impl_value_8c16b,
    __Cr_source_location___impl_value_94768,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGT_usize_usize, CmpHelperLT_u32_usize, CmpHelperNE_c566, CmpHelperNE_mutrtcvoid_u8_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_SweeperTest;
use crate::test_::unittests::heap::cppgc::test_platform::{TestPlatform, TestPlatform_DisableBackgroundTasksScope};
use crate::test_::unittests::heap::cppgc::tests::{TestWithHeap, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_e55d7,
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

pub static g_destructor_callcount: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed_vtable<const Size: usize> {
    pub destroy: unsafe fn(*mut GCed<Size>),
    pub delete: unsafe fn(*mut GCed<Size>),
    pub Trace: unsafe fn(*const GCed<Size>, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed<const Size: usize> {
    pub vptr: *const rt::Table,
    pub array: [i8; Size],
}

pub static GCed_128_VTABLE: rt::Const<(rt::VTable<GCed_vtable<128>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_vtable::<128> {
        destroy: GCed::<128>::local_dtor_ec36c,
        delete: |p0| unsafe {
            GCed::<128>::local_dtor_ec36c(p0);
            GarbageCollected::<GCed<128>>::op_delete(p0 as *mut rt::c_void);
        },
        Trace: GCed::<128>::local_Trace_Visitor_ptr_const_ea456,
    },
},));

impl GCed<128> {
    #[inline]
    pub unsafe fn local_ctor_f5848(this: *mut Self) {
        (*this).vptr = &raw const GCed_128_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn local_dtor_ec36c(this: *mut Self) {
        (*this).vptr = &raw const GCed_128_VTABLE.0.0.slots as *const rt::Table;
        *g_destructor_callcount.p() = (*g_destructor_callcount.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_ea456(this: *const Self, p1: *mut Visitor) {}
}

pub static GCed_131072_VTABLE: rt::Const<(rt::VTable<GCed_vtable<131072>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_vtable::<131072> {
        destroy: GCed::<131072>::local_dtor_e111c,
        delete: |p0| unsafe {
            GCed::<131072>::local_dtor_e111c(p0);
            GarbageCollected::<GCed<131072>>::op_delete(p0 as *mut rt::c_void);
        },
        Trace: GCed::<131072>::local_Trace_Visitor_ptr_const_98ec6,
    },
},));

impl GCed<131072> {
    #[inline]
    pub unsafe fn local_ctor_ee02a(this: *mut Self) {
        (*this).vptr = &raw const GCed_131072_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn local_dtor_e111c(this: *mut Self) {
        (*this).vptr = &raw const GCed_131072_VTABLE.0.0.slots as *const rt::Table;
        *g_destructor_callcount.p() = (*g_destructor_callcount.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_98ec6(this: *const Self, p1: *mut Visitor) {}
}

pub static GCed_1_VTABLE: rt::Const<(rt::VTable<GCed_vtable<1>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_vtable::<1> {
        destroy: GCed::<1>::local_dtor_4bf5d,
        delete: |p0| unsafe {
            GCed::<1>::local_dtor_4bf5d(p0);
            GarbageCollected::<GCed<1>>::op_delete(p0 as *mut rt::c_void);
        },
        Trace: GCed::<1>::local_Trace_Visitor_ptr_const_a82c5,
    },
},));

impl GCed<1> {
    #[inline]
    pub unsafe fn local_new_4d750() -> Self {
        Self { vptr: &raw const GCed_1_VTABLE.0.0.slots as *const rt::Table, array: [0; 1] }
    }

    #[inline]
    pub unsafe fn local_dtor_4bf5d(this: *mut Self) {
        (*this).vptr = &raw const GCed_1_VTABLE.0.0.slots as *const rt::Table;
        *g_destructor_callcount.p() = (*g_destructor_callcount.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_a82c5(this: *const Self, p1: *mut Visitor) {}
}

pub static GCed_240_VTABLE: rt::Const<(rt::VTable<GCed_vtable<240>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_vtable::<240> {
        destroy: GCed::<240>::local_dtor_8f3e7,
        delete: |p0| unsafe {
            GCed::<240>::local_dtor_8f3e7(p0);
            GarbageCollected::<GCed<240>>::op_delete(p0 as *mut rt::c_void);
        },
        Trace: GCed::<240>::local_Trace_Visitor_ptr_const_89539,
    },
},));

impl GCed<240> {
    #[inline]
    pub unsafe fn local_ctor_67273(this: *mut Self) {
        (*this).vptr = &raw const GCed_240_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn local_dtor_8f3e7(this: *mut Self) {
        (*this).vptr = &raw const GCed_240_VTABLE.0.0.slots as *const rt::Table;
        *g_destructor_callcount.p() = (*g_destructor_callcount.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_89539(this: *const Self, p1: *mut Visitor) {}
}

pub static GCed_256_VTABLE: rt::Const<(rt::VTable<GCed_vtable<256>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_vtable::<256> {
        destroy: GCed::<256>::local_dtor_4bbed,
        delete: |p0| unsafe {
            GCed::<256>::local_dtor_4bbed(p0);
            GarbageCollected::<GCed<256>>::op_delete(p0 as *mut rt::c_void);
        },
        Trace: GCed::<256>::local_Trace_Visitor_ptr_const_3bbd6,
    },
},));

impl GCed<256> {
    #[inline]
    pub unsafe fn local_ctor_13347(this: *mut Self) {
        (*this).vptr = &raw const GCed_256_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn local_dtor_4bbed(this: *mut Self) {
        (*this).vptr = &raw const GCed_256_VTABLE.0.0.slots as *const rt::Table;
        *g_destructor_callcount.p() = (*g_destructor_callcount.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_3bbd6(this: *const Self, p1: *mut Visitor) {}
}

pub static GCed_32_VTABLE: rt::Const<(rt::VTable<GCed_vtable<32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_vtable::<32> {
        destroy: GCed::<32>::local_dtor_2aa8f,
        delete: |p0| unsafe {
            GCed::<32>::local_dtor_2aa8f(p0);
            GarbageCollected::<GCed<32>>::op_delete(p0 as *mut rt::c_void);
        },
        Trace: GCed::<32>::local_Trace_Visitor_ptr_const_3ad6b,
    },
},));

impl GCed<32> {
    #[inline]
    pub unsafe fn local_new_53329() -> Self {
        Self { vptr: &raw const GCed_32_VTABLE.0.0.slots as *const rt::Table, array: [0; 32] }
    }

    #[inline]
    pub unsafe fn local_dtor_2aa8f(this: *mut Self) {
        (*this).vptr = &raw const GCed_32_VTABLE.0.0.slots as *const rt::Table;
        *g_destructor_callcount.p() = (*g_destructor_callcount.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_3ad6b(this: *const Self, p1: *mut Visitor) {}
}

pub static GCed_64_VTABLE: rt::Const<(rt::VTable<GCed_vtable<64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_vtable::<64> {
        destroy: GCed::<64>::local_dtor_a80f4,
        delete: |p0| unsafe {
            GCed::<64>::local_dtor_a80f4(p0);
            GarbageCollected::<GCed<64>>::op_delete(p0 as *mut rt::c_void);
        },
        Trace: GCed::<64>::local_Trace_Visitor_ptr_const_0d0fb,
    },
},));

impl GCed<64> {
    #[inline]
    pub unsafe fn local_new_79a45() -> Self {
        Self { vptr: &raw const GCed_64_VTABLE.0.0.slots as *const rt::Table, array: [0; 64] }
    }

    #[inline]
    pub unsafe fn local_dtor_a80f4(this: *mut Self) {
        (*this).vptr = &raw const GCed_64_VTABLE.0.0.slots as *const rt::Table;
        *g_destructor_callcount.p() = (*g_destructor_callcount.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_0d0fb(this: *const Self, p1: *mut Visitor) {}
}

pub static GCed_8_VTABLE: rt::Const<(rt::VTable<GCed_vtable<8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_vtable::<8> {
        destroy: GCed::<8>::local_dtor_fcdf9,
        delete: |p0| unsafe {
            GCed::<8>::local_dtor_fcdf9(p0);
            GarbageCollected::<GCed<8>>::op_delete(p0 as *mut rt::c_void);
        },
        Trace: GCed::<8>::local_Trace_Visitor_ptr_const_b10e9,
    },
},));

impl GCed<8> {
    #[inline]
    pub unsafe fn local_new_0cae5() -> Self {
        Self { vptr: &raw const GCed_8_VTABLE.0.0.slots as *const rt::Table, array: [0; 8] }
    }

    #[inline]
    pub unsafe fn local_dtor_fcdf9(this: *mut Self) {
        (*this).vptr = &raw const GCed_8_VTABLE.0.0.slots as *const rt::Table;
        *g_destructor_callcount.p() = (*g_destructor_callcount.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_b10e9(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_vtable {
    pub destroy: unsafe fn(*mut SweeperTest),
    pub delete: unsafe fn(*mut SweeperTest),
    pub SetUp: unsafe fn(*mut SweeperTest),
    pub TearDown: unsafe fn(*mut SweeperTest),
    pub TestBody: unsafe fn(*mut SweeperTest),
    pub Setup: unsafe fn(*mut SweeperTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SweeperTest_VTABLE: rt::Const<(rt::VTable<SweeperTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTest_vtable {
        destroy: SweeperTest::dtor,
        delete: |p0| unsafe {
            SweeperTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SweeperTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const SweeperTest_VTABLE.0.0.slots as *const rt::Table;
        *g_destructor_callcount.p() = 0;
    }

    #[inline]
    pub unsafe fn Sweep(this: *mut Self) {
        let heap = Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap));
        TestWithHeap::ResetLinearAllocationBuffers(this as *mut TestWithHeap);
        let sweeper = HeapBase::sweeper(heap as *mut HeapBase);
        // Pretend do finish marking as StatsCollector verifies that Notify*
        // methods are called in the right order.
        StatsCollector::NotifyMarkingStarted(
            HeapBase::stats_collector(heap as *mut HeapBase),
            collection_type::kMajor,
            heap_marking_type::kAtomic,
            marking_config_is_forced_gc::kNotForced,
        );
        StatsCollector::NotifyMarkingCompleted(HeapBase::stats_collector(heap as *mut HeapBase), 0);
        let sweeping_config = SweepingConfig {
            sweeping_type: heap_sweeping_type::kAtomic,
            compactable_space_handling: sweeping_config_compactable_space_handling::kSweep,
            free_memory_handling: free_memory_handling::kRetainMemory,
        };
        Sweeper::Start(sweeper, sweeping_config);
        Sweeper::FinishIfRunning(sweeper);
    }

    #[inline]
    pub unsafe fn MarkObject(this: *mut Self, payload: *mut rt::c_void) {
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(payload);
        HeapObjectHeader::TryMarkAtomic(header);
        let page = BasePage::internal_FromPayload_void_ptr_18f29(header as *mut rt::c_void);
        BasePage::IncrementMarkedBytes(
            page,
            if BasePage::is_large(page) {
                LargePage::PayloadSize(LargePage::internal_From_BasePage_ptr_458e0(page))
            } else {
                HeapObjectHeader::AllocatedSize_0(header)
            },
        );
    }

    #[inline]
    pub unsafe fn GetBackend(this: *mut Self) -> *mut PageBackend {
        HeapBase::page_backend(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap)) as *mut HeapBase
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_SweepUnmarkedNormalObject_Test {
    pub base: SweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_SweepUnmarkedNormalObject_Test_vtable {
    pub destroy: unsafe fn(*mut SweeperTest_SweepUnmarkedNormalObject_Test),
    pub delete: unsafe fn(*mut SweeperTest_SweepUnmarkedNormalObject_Test),
    pub SetUp: unsafe fn(*mut SweeperTest_SweepUnmarkedNormalObject_Test),
    pub TearDown: unsafe fn(*mut SweeperTest_SweepUnmarkedNormalObject_Test),
    pub TestBody: unsafe fn(*mut SweeperTest_SweepUnmarkedNormalObject_Test),
    pub Setup: unsafe fn(*mut SweeperTest_SweepUnmarkedNormalObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SweeperTest_SweepUnmarkedNormalObject_Test_VTABLE: rt::Const<(
    rt::VTable<SweeperTest_SweepUnmarkedNormalObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTest_SweepUnmarkedNormalObject_Test_vtable {
        destroy: SweeperTest_SweepUnmarkedNormalObject_Test::dtor,
        delete: |p0| unsafe {
            SweeperTest_SweepUnmarkedNormalObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SweeperTest_SweepUnmarkedNormalObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SweeperTest_SweepUnmarkedNormalObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SweeperTest::ctor(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SweeperTest_SweepUnmarkedNormalObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        cppgc_MakeGarbageCollected_GCed_8_AllocationHandle_ref_336_6cd51(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        SweeperTest::Sweep(this as *mut SweeperTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &1,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static SweeperTest_SweepUnmarkedNormalObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SweeperTest_SweepUnmarkedNormalObject_Test_test_info_() {
    *SweeperTest_SweepUnmarkedNormalObject_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6c20);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SweepUnmarkedNormalObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    76,
                );
                t_2.live()
            },
            GetTypeId_SweeperTest(),
            SuiteApiResolver::<SweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                76,
            ),
            SuiteApiResolver::<SweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                76,
            ),
            unique_ptr_6c20::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SweeperTest_SweepUnmarkedNormalObject_Test>>(
                    TestFactoryImpl::<SweeperTest_SweepUnmarkedNormalObject_Test>::internal_new_d6fe2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTest_SweepUnmarkedNormalObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SweeperTest::dtor(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_DontSweepMarkedNormalObject_Test {
    pub base: SweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_DontSweepMarkedNormalObject_Test_vtable {
    pub destroy: unsafe fn(*mut SweeperTest_DontSweepMarkedNormalObject_Test),
    pub delete: unsafe fn(*mut SweeperTest_DontSweepMarkedNormalObject_Test),
    pub SetUp: unsafe fn(*mut SweeperTest_DontSweepMarkedNormalObject_Test),
    pub TearDown: unsafe fn(*mut SweeperTest_DontSweepMarkedNormalObject_Test),
    pub TestBody: unsafe fn(*mut SweeperTest_DontSweepMarkedNormalObject_Test),
    pub Setup: unsafe fn(*mut SweeperTest_DontSweepMarkedNormalObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SweeperTest_DontSweepMarkedNormalObject_Test_VTABLE: rt::Const<(
    rt::VTable<SweeperTest_DontSweepMarkedNormalObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTest_DontSweepMarkedNormalObject_Test_vtable {
        destroy: SweeperTest_DontSweepMarkedNormalObject_Test::dtor,
        delete: |p0| unsafe {
            SweeperTest_DontSweepMarkedNormalObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SweeperTest_DontSweepMarkedNormalObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SweeperTest_DontSweepMarkedNormalObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SweeperTest::ctor(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SweeperTest_DontSweepMarkedNormalObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = cppgc_MakeGarbageCollected_GCed_8_AllocationHandle_ref_336_6cd51(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        SweeperTest::MarkObject(this as *mut SweeperTest, object as *mut rt::c_void);
        let page = BasePage::internal_FromPayload_void_ptr_18f29(object as *mut rt::c_void);
        let space = BasePage::space(page);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        SweeperTest::Sweep(this as *mut SweeperTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Check that page is returned back to the space.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_c566(
                &raw mut gtest_ar,
                c"space.end()".as_ptr(),
                c"std::find(space.begin(), space.end(), page)".as_ptr(),
                &BaseSpace::end(space),
                &__Cr_find_T_T_T_232_a6d55::<BasePage>(BaseSpace::begin(space), BaseSpace::end(space), &raw const page),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_u8_ptr(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"GetBackend()->Lookup(reinterpret_cast<Address>(object))".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &PageBackend::Lookup(SweeperTest::GetBackend(this as *mut SweeperTest), object as *const u8),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static SweeperTest_DontSweepMarkedNormalObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SweeperTest_DontSweepMarkedNormalObject_Test_test_info_() {
    *SweeperTest_DontSweepMarkedNormalObject_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e689);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DontSweepMarkedNormalObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            GetTypeId_SweeperTest(),
            SuiteApiResolver::<SweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<SweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                89,
            ),
            unique_ptr_e689::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SweeperTest_DontSweepMarkedNormalObject_Test>>(
                    TestFactoryImpl::<SweeperTest_DontSweepMarkedNormalObject_Test>::internal_new_7d7de(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTest_DontSweepMarkedNormalObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SweeperTest::dtor(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_SweepUnmarkedLargeObject_Test {
    pub base: SweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_SweepUnmarkedLargeObject_Test_vtable {
    pub destroy: unsafe fn(*mut SweeperTest_SweepUnmarkedLargeObject_Test),
    pub delete: unsafe fn(*mut SweeperTest_SweepUnmarkedLargeObject_Test),
    pub SetUp: unsafe fn(*mut SweeperTest_SweepUnmarkedLargeObject_Test),
    pub TearDown: unsafe fn(*mut SweeperTest_SweepUnmarkedLargeObject_Test),
    pub TestBody: unsafe fn(*mut SweeperTest_SweepUnmarkedLargeObject_Test),
    pub Setup: unsafe fn(*mut SweeperTest_SweepUnmarkedLargeObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SweeperTest_SweepUnmarkedLargeObject_Test_VTABLE: rt::Const<(
    rt::VTable<SweeperTest_SweepUnmarkedLargeObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTest_SweepUnmarkedLargeObject_Test_vtable {
        destroy: SweeperTest_SweepUnmarkedLargeObject_Test::dtor,
        delete: |p0| unsafe {
            SweeperTest_SweepUnmarkedLargeObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SweeperTest_SweepUnmarkedLargeObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SweeperTest_SweepUnmarkedLargeObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SweeperTest::ctor(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SweeperTest_SweepUnmarkedLargeObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = cppgc_MakeGarbageCollected_GCed_131072_AllocationHandle_ref_336_10a50(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let page = BasePage::internal_FromPayload_void_ptr_18f29(object as *mut rt::c_void);
        let space = BasePage::space(page);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        SweeperTest::Sweep(this as *mut SweeperTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &1,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Check that page is gone.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_bea55::<*mut BasePage>(
                &raw mut gtest_ar,
                c"space.end()".as_ptr(),
                c"std::find(space.begin(), space.end(), page)".as_ptr(),
                &BaseSpace::end(space),
                &__Cr_find_T_T_T_232_a6d55::<BasePage>(BaseSpace::begin(space), BaseSpace::end(space), &raw const page),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        122,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"GetBackend()->Lookup(reinterpret_cast<Address>(object))".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageBackend::Lookup(SweeperTest::GetBackend(this as *mut SweeperTest), object as *const u8),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static SweeperTest_SweepUnmarkedLargeObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SweeperTest_SweepUnmarkedLargeObject_Test_test_info_() {
    *SweeperTest_SweepUnmarkedLargeObject_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_be45);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SweepUnmarkedLargeObject".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        108,
                    );
                    t_2.live()
                },
                GetTypeId_SweeperTest(),
                SuiteApiResolver::<SweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                    c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                    108,
                ),
                SuiteApiResolver::<SweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                    c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                    108,
                ),
                unique_ptr_be45::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SweeperTest_SweepUnmarkedLargeObject_Test>>(
                        TestFactoryImpl::<SweeperTest_SweepUnmarkedLargeObject_Test>::internal_new_eb698(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SweeperTest_SweepUnmarkedLargeObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SweeperTest::dtor(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_DontSweepMarkedLargeObject_Test {
    pub base: SweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_DontSweepMarkedLargeObject_Test_vtable {
    pub destroy: unsafe fn(*mut SweeperTest_DontSweepMarkedLargeObject_Test),
    pub delete: unsafe fn(*mut SweeperTest_DontSweepMarkedLargeObject_Test),
    pub SetUp: unsafe fn(*mut SweeperTest_DontSweepMarkedLargeObject_Test),
    pub TearDown: unsafe fn(*mut SweeperTest_DontSweepMarkedLargeObject_Test),
    pub TestBody: unsafe fn(*mut SweeperTest_DontSweepMarkedLargeObject_Test),
    pub Setup: unsafe fn(*mut SweeperTest_DontSweepMarkedLargeObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SweeperTest_DontSweepMarkedLargeObject_Test_VTABLE: rt::Const<(
    rt::VTable<SweeperTest_DontSweepMarkedLargeObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTest_DontSweepMarkedLargeObject_Test_vtable {
        destroy: SweeperTest_DontSweepMarkedLargeObject_Test::dtor,
        delete: |p0| unsafe {
            SweeperTest_DontSweepMarkedLargeObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SweeperTest_DontSweepMarkedLargeObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SweeperTest_DontSweepMarkedLargeObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SweeperTest::ctor(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SweeperTest_DontSweepMarkedLargeObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = cppgc_MakeGarbageCollected_GCed_131072_AllocationHandle_ref_336_10a50(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        SweeperTest::MarkObject(this as *mut SweeperTest, object as *mut rt::c_void);
        let page = BasePage::internal_FromPayload_void_ptr_18f29(object as *mut rt::c_void);
        let space = BasePage::space(page);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        SweeperTest::Sweep(this as *mut SweeperTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Check that page is returned back to the space.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_c566(
                &raw mut gtest_ar,
                c"space.end()".as_ptr(),
                c"std::find(space.begin(), space.end(), page)".as_ptr(),
                &BaseSpace::end(space),
                &__Cr_find_T_T_T_232_a6d55::<BasePage>(BaseSpace::begin(space), BaseSpace::end(space), &raw const page),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_u8_ptr(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"GetBackend()->Lookup(reinterpret_cast<Address>(object))".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &PageBackend::Lookup(SweeperTest::GetBackend(this as *mut SweeperTest), object as *const u8),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static SweeperTest_DontSweepMarkedLargeObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SweeperTest_DontSweepMarkedLargeObject_Test_test_info_() {
    *SweeperTest_DontSweepMarkedLargeObject_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_09a8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DontSweepMarkedLargeObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            GetTypeId_SweeperTest(),
            SuiteApiResolver::<SweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver::<SweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                126,
            ),
            unique_ptr_09a8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SweeperTest_DontSweepMarkedLargeObject_Test>>(
                    TestFactoryImpl::<SweeperTest_DontSweepMarkedLargeObject_Test>::internal_new_949cb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTest_DontSweepMarkedLargeObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SweeperTest::dtor(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_SweepMultipleObjectsOnPage_Test {
    pub base: SweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_SweepMultipleObjectsOnPage_Test_vtable {
    pub destroy: unsafe fn(*mut SweeperTest_SweepMultipleObjectsOnPage_Test),
    pub delete: unsafe fn(*mut SweeperTest_SweepMultipleObjectsOnPage_Test),
    pub SetUp: unsafe fn(*mut SweeperTest_SweepMultipleObjectsOnPage_Test),
    pub TearDown: unsafe fn(*mut SweeperTest_SweepMultipleObjectsOnPage_Test),
    pub TestBody: unsafe fn(*mut SweeperTest_SweepMultipleObjectsOnPage_Test),
    pub Setup: unsafe fn(*mut SweeperTest_SweepMultipleObjectsOnPage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SweeperTest_SweepMultipleObjectsOnPage_Test_VTABLE: rt::Const<(
    rt::VTable<SweeperTest_SweepMultipleObjectsOnPage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTest_SweepMultipleObjectsOnPage_Test_vtable {
        destroy: SweeperTest_SweepMultipleObjectsOnPage_Test::dtor,
        delete: |p0| unsafe {
            SweeperTest_SweepMultipleObjectsOnPage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SweeperTest_SweepMultipleObjectsOnPage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SweeperTest_SweepMultipleObjectsOnPage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SweeperTest::ctor(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SweeperTest_SweepMultipleObjectsOnPage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kNumberOfObjects: usize = 5373;
        for _ in 0..kNumberOfObjects {
            cppgc_MakeGarbageCollected_GCed_8_AllocationHandle_ref_336_6cd51(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            ));
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        SweeperTest::Sweep(this as *mut SweeperTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kNumberOfObjects".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &raw const kNumberOfObjects,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static SweeperTest_SweepMultipleObjectsOnPage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SweeperTest_SweepMultipleObjectsOnPage_Test_test_info_() {
    *SweeperTest_SweepMultipleObjectsOnPage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b812);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SweepMultipleObjectsOnPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    145,
                );
                t_2.live()
            },
            GetTypeId_SweeperTest(),
            SuiteApiResolver::<SweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                145,
            ),
            SuiteApiResolver::<SweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                145,
            ),
            unique_ptr_b812::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SweeperTest_SweepMultipleObjectsOnPage_Test>>(
                    TestFactoryImpl::<SweeperTest_SweepMultipleObjectsOnPage_Test>::internal_new_d511e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTest_SweepMultipleObjectsOnPage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SweeperTest::dtor(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_SweepObjectsOnAllArenas_Test {
    pub base: SweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_SweepObjectsOnAllArenas_Test_vtable {
    pub destroy: unsafe fn(*mut SweeperTest_SweepObjectsOnAllArenas_Test),
    pub delete: unsafe fn(*mut SweeperTest_SweepObjectsOnAllArenas_Test),
    pub SetUp: unsafe fn(*mut SweeperTest_SweepObjectsOnAllArenas_Test),
    pub TearDown: unsafe fn(*mut SweeperTest_SweepObjectsOnAllArenas_Test),
    pub TestBody: unsafe fn(*mut SweeperTest_SweepObjectsOnAllArenas_Test),
    pub Setup: unsafe fn(*mut SweeperTest_SweepObjectsOnAllArenas_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SweeperTest_SweepObjectsOnAllArenas_Test_VTABLE: rt::Const<(
    rt::VTable<SweeperTest_SweepObjectsOnAllArenas_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTest_SweepObjectsOnAllArenas_Test_vtable {
        destroy: SweeperTest_SweepObjectsOnAllArenas_Test::dtor,
        delete: |p0| unsafe {
            SweeperTest_SweepObjectsOnAllArenas_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SweeperTest_SweepObjectsOnAllArenas_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SweeperTest_SweepObjectsOnAllArenas_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SweeperTest::ctor(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SweeperTest_SweepObjectsOnAllArenas_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_84f10(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        cppgc_MakeGarbageCollected_GCed_32_AllocationHandle_ref_336_059ab(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        cppgc_MakeGarbageCollected_GCed_64_AllocationHandle_ref_336_c0da9(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        cppgc_MakeGarbageCollected_GCed_128_AllocationHandle_ref_336_4040b(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        cppgc_MakeGarbageCollected_GCed_131072_AllocationHandle_ref_336_10a50(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        SweeperTest::Sweep(this as *mut SweeperTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &5,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        174,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static SweeperTest_SweepObjectsOnAllArenas_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SweeperTest_SweepObjectsOnAllArenas_Test_test_info_() {
    *SweeperTest_SweepObjectsOnAllArenas_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_4c15);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SweepObjectsOnAllArenas".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        162,
                    );
                    t_2.live()
                },
                GetTypeId_SweeperTest(),
                SuiteApiResolver::<SweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                    c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                    162,
                ),
                SuiteApiResolver::<SweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                    c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                    162,
                ),
                unique_ptr_4c15::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SweeperTest_SweepObjectsOnAllArenas_Test>>(
                        TestFactoryImpl::<SweeperTest_SweepObjectsOnAllArenas_Test>::internal_new_0c73d(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SweeperTest_SweepObjectsOnAllArenas_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SweeperTest::dtor(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_SweepMultiplePagesInSingleSpace_Test {
    pub base: SweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_SweepMultiplePagesInSingleSpace_Test_vtable {
    pub destroy: unsafe fn(*mut SweeperTest_SweepMultiplePagesInSingleSpace_Test),
    pub delete: unsafe fn(*mut SweeperTest_SweepMultiplePagesInSingleSpace_Test),
    pub SetUp: unsafe fn(*mut SweeperTest_SweepMultiplePagesInSingleSpace_Test),
    pub TearDown: unsafe fn(*mut SweeperTest_SweepMultiplePagesInSingleSpace_Test),
    pub TestBody: unsafe fn(*mut SweeperTest_SweepMultiplePagesInSingleSpace_Test),
    pub Setup:
        unsafe fn(*mut SweeperTest_SweepMultiplePagesInSingleSpace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SweeperTest_SweepMultiplePagesInSingleSpace_Test_VTABLE: rt::Const<(
    rt::VTable<SweeperTest_SweepMultiplePagesInSingleSpace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTest_SweepMultiplePagesInSingleSpace_Test_vtable {
        destroy: SweeperTest_SweepMultiplePagesInSingleSpace_Test::dtor,
        delete: |p0| unsafe {
            SweeperTest_SweepMultiplePagesInSingleSpace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SweeperTest_SweepMultiplePagesInSingleSpace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SweeperTest_SweepMultiplePagesInSingleSpace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SweeperTest::ctor(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SweeperTest_SweepMultiplePagesInSingleSpace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        cppgc_MakeGarbageCollected_GCed_131072_AllocationHandle_ref_336_10a50(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        cppgc_MakeGarbageCollected_GCed_131072_AllocationHandle_ref_336_10a50(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        cppgc_MakeGarbageCollected_GCed_131072_AllocationHandle_ref_336_10a50(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        SweeperTest::Sweep(this as *mut SweeperTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &3,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static SweeperTest_SweepMultiplePagesInSingleSpace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SweeperTest_SweepMultiplePagesInSingleSpace_Test_test_info_() {
    *SweeperTest_SweepMultiplePagesInSingleSpace_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4dc7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SweepMultiplePagesInSingleSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    177,
                );
                t_2.live()
            },
            GetTypeId_SweeperTest(),
            SuiteApiResolver::<SweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                177,
            ),
            SuiteApiResolver::<SweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                177,
            ),
            unique_ptr_4dc7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SweeperTest_SweepMultiplePagesInSingleSpace_Test>>(
                    TestFactoryImpl::<SweeperTest_SweepMultiplePagesInSingleSpace_Test>::internal_new_49ef4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTest_SweepMultiplePagesInSingleSpace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SweeperTest::dtor(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_CoalesceFreeListEntries_Test {
    pub base: SweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_CoalesceFreeListEntries_Test_vtable {
    pub destroy: unsafe fn(*mut SweeperTest_CoalesceFreeListEntries_Test),
    pub delete: unsafe fn(*mut SweeperTest_CoalesceFreeListEntries_Test),
    pub SetUp: unsafe fn(*mut SweeperTest_CoalesceFreeListEntries_Test),
    pub TearDown: unsafe fn(*mut SweeperTest_CoalesceFreeListEntries_Test),
    pub TestBody: unsafe fn(*mut SweeperTest_CoalesceFreeListEntries_Test),
    pub Setup: unsafe fn(*mut SweeperTest_CoalesceFreeListEntries_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SweeperTest_CoalesceFreeListEntries_Test_VTABLE: rt::Const<(
    rt::VTable<SweeperTest_CoalesceFreeListEntries_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTest_CoalesceFreeListEntries_Test_vtable {
        destroy: SweeperTest_CoalesceFreeListEntries_Test::dtor,
        delete: |p0| unsafe {
            SweeperTest_CoalesceFreeListEntries_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SweeperTest_CoalesceFreeListEntries_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SweeperTest_CoalesceFreeListEntries_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SweeperTest::ctor(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SweeperTest_CoalesceFreeListEntries_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object1 = cppgc_MakeGarbageCollected_GCed_32_AllocationHandle_ref_336_059ab(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let object2 = cppgc_MakeGarbageCollected_GCed_32_AllocationHandle_ref_336_059ab(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let object3 = cppgc_MakeGarbageCollected_GCed_32_AllocationHandle_ref_336_059ab(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let object4 = cppgc_MakeGarbageCollected_GCed_32_AllocationHandle_ref_336_059ab(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        SweeperTest::MarkObject(this as *mut SweeperTest, object1 as *mut rt::c_void);
        SweeperTest::MarkObject(this as *mut SweeperTest, object4 as *mut rt::c_void);
        let object2_start = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object2 as *mut rt::c_void) as *mut u8;
        let object3_end = (HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object3 as *mut rt::c_void) as *mut u8)
            .add(HeapObjectHeader::AllocatedSize_0(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                object3 as *mut rt::c_void,
            )));
        let page = BasePage::internal_FromPayload_void_ptr_18f29(object2 as *mut rt::c_void) as *const BasePage;
        let freelist =
            NormalPageSpace::free_list(NormalPageSpace::internal_From_BaseSpace_ref_23387(BasePage::space(page)))
                as *const FreeList;
        let coalesced_block = FreeList_Block {
            address: object2_start as *mut rt::c_void,
            size: rt::ptr_diff(object3_end, object2_start) as usize,
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        216,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(FreeList::ContainsForTesting(freelist, coalesced_block)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        217,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"freelist.ContainsForTesting(coalesced_block)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        SweeperTest::Sweep(this as *mut SweeperTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &2,
                g_destructor_callcount.p(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        221,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(FreeList::ContainsForTesting(freelist, coalesced_block)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        222,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"freelist.ContainsForTesting(coalesced_block)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static SweeperTest_CoalesceFreeListEntries_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SweeperTest_CoalesceFreeListEntries_Test_test_info_() {
    *SweeperTest_CoalesceFreeListEntries_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_b747);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"CoalesceFreeListEntries".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        192,
                    );
                    t_2.live()
                },
                GetTypeId_SweeperTest(),
                SuiteApiResolver::<SweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                    c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                    192,
                ),
                SuiteApiResolver::<SweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                    c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                    192,
                ),
                unique_ptr_b747::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SweeperTest_CoalesceFreeListEntries_Test>>(
                        TestFactoryImpl::<SweeperTest_CoalesceFreeListEntries_Test>::internal_new_b417c(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SweeperTest_CoalesceFreeListEntries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SweeperTest::dtor(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInDestructor {
    pub heap_: *mut Heap,
}

impl GCInDestructor {
    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self { Self { heap_: heap } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Instead of directly calling GC, allocations should be supported here as
        // well.
        Heap::CollectGarbage((*this).heap_, GCConfig::ConservativeAtomicConfig());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_SweepDoesNotTriggerRecursiveGC_Test {
    pub base: SweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_SweepDoesNotTriggerRecursiveGC_Test_vtable {
    pub destroy: unsafe fn(*mut SweeperTest_SweepDoesNotTriggerRecursiveGC_Test),
    pub delete: unsafe fn(*mut SweeperTest_SweepDoesNotTriggerRecursiveGC_Test),
    pub SetUp: unsafe fn(*mut SweeperTest_SweepDoesNotTriggerRecursiveGC_Test),
    pub TearDown: unsafe fn(*mut SweeperTest_SweepDoesNotTriggerRecursiveGC_Test),
    pub TestBody: unsafe fn(*mut SweeperTest_SweepDoesNotTriggerRecursiveGC_Test),
    pub Setup:
        unsafe fn(*mut SweeperTest_SweepDoesNotTriggerRecursiveGC_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SweeperTest_SweepDoesNotTriggerRecursiveGC_Test_VTABLE: rt::Const<(
    rt::VTable<SweeperTest_SweepDoesNotTriggerRecursiveGC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTest_SweepDoesNotTriggerRecursiveGC_Test_vtable {
        destroy: SweeperTest_SweepDoesNotTriggerRecursiveGC_Test::dtor,
        delete: |p0| unsafe {
            SweeperTest_SweepDoesNotTriggerRecursiveGC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SweeperTest_SweepDoesNotTriggerRecursiveGC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SweeperTest_SweepDoesNotTriggerRecursiveGC_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SweeperTest::ctor(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SweeperTest_SweepDoesNotTriggerRecursiveGC_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut internal_heap = Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base));
        let saved_epoch = Heap::epoch(internal_heap);
        MakeGarbageCollected_GCInDestructor_Heap_ptr_ref(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &raw mut internal_heap,
        );
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"saved_epoch + 1".as_ptr(),
                c"internal_heap->epoch()".as_ptr(),
                &saved_epoch.wrapping_add(1),
                &Heap::epoch(internal_heap),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static SweeperTest_SweepDoesNotTriggerRecursiveGC_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SweeperTest_SweepDoesNotTriggerRecursiveGC_Test_test_info_() {
    *SweeperTest_SweepDoesNotTriggerRecursiveGC_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_be1f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SweepDoesNotTriggerRecursiveGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    243,
                );
                t_2.live()
            },
            GetTypeId_SweeperTest(),
            SuiteApiResolver::<SweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<SweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                243,
            ),
            unique_ptr_be1f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SweeperTest_SweepDoesNotTriggerRecursiveGC_Test>>(
                    TestFactoryImpl::<SweeperTest_SweepDoesNotTriggerRecursiveGC_Test>::internal_new_ba778(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTest_SweepDoesNotTriggerRecursiveGC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SweeperTest::dtor(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_UnmarkObjects_Test {
    pub base: SweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_UnmarkObjects_Test_vtable {
    pub destroy: unsafe fn(*mut SweeperTest_UnmarkObjects_Test),
    pub delete: unsafe fn(*mut SweeperTest_UnmarkObjects_Test),
    pub SetUp: unsafe fn(*mut SweeperTest_UnmarkObjects_Test),
    pub TearDown: unsafe fn(*mut SweeperTest_UnmarkObjects_Test),
    pub TestBody: unsafe fn(*mut SweeperTest_UnmarkObjects_Test),
    pub Setup: unsafe fn(*mut SweeperTest_UnmarkObjects_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SweeperTest_UnmarkObjects_Test_VTABLE: rt::Const<(rt::VTable<SweeperTest_UnmarkObjects_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SweeperTest_UnmarkObjects_Test_vtable {
            destroy: SweeperTest_UnmarkObjects_Test::dtor,
            delete: |p0| unsafe {
                SweeperTest_UnmarkObjects_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SweeperTest_UnmarkObjects_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SweeperTest_UnmarkObjects_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SweeperTest::ctor(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SweeperTest_UnmarkObjects_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let normal_object = cppgc_MakeGarbageCollected_GCed_32_AllocationHandle_ref_336_059ab(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let large_object = cppgc_MakeGarbageCollected_GCed_131072_AllocationHandle_ref_336_10a50(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let normal_object_header =
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(normal_object as *mut rt::c_void);
        let large_object_header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(large_object as *mut rt::c_void);
        SweeperTest::MarkObject(this as *mut SweeperTest, normal_object as *mut rt::c_void);
        SweeperTest::MarkObject(this as *mut SweeperTest, large_object as *mut rt::c_void);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(normal_object_header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        263,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"normal_object_header.IsMarked()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(large_object_header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        264,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"large_object_header.IsMarked()".as_ptr(),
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
        SweeperTest::Sweep(this as *mut SweeperTest);
        if HeapBase::generational_gc_supported(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
            &raw const (*this).base.base,
        )) as *const HeapBase)
        {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(normal_object_header)),
                    expected_result: true,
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
                                __data_: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            269,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_12.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"normal_object_header.IsMarked()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_12.live()
                            }),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(large_object_header)),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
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
                                __data_: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            270,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_16.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"large_object_header.IsMarked()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_16.live()
                            }),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        } else {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(normal_object_header)),
                    expected_result: false,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_17, Message);
                        rt::temp!(t_20, basic_string<i8>);
                        rt::temp!(t_19, AssertHelper);
                        Message::ctor(t_17.p());
                        let a_18 = t_17.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_19.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            272,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_20.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"normal_object_header.IsMarked()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_20.live()
                            }),
                        );
                        AssertHelper::op_assign(t_19.live(), a_18);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(large_object_header)),
                    expected_result: false,
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_21, Message);
                        rt::temp!(t_24, basic_string<i8>);
                        rt::temp!(t_23, AssertHelper);
                        Message::ctor(t_21.p());
                        let a_22 = t_21.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_23.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            273,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_24.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"large_object_header.IsMarked()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_24.live()
                            }),
                        );
                        AssertHelper::op_assign(t_23.live(), a_22);
                    }
                }
            }
        }
    }
}

pub static SweeperTest_UnmarkObjects_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SweeperTest_UnmarkObjects_Test_test_info_() {
    *SweeperTest_UnmarkObjects_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_467f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnmarkObjects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    251,
                );
                t_2.live()
            },
            GetTypeId_SweeperTest(),
            SuiteApiResolver::<SweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                251,
            ),
            SuiteApiResolver::<SweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                251,
            ),
            unique_ptr_467f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SweeperTest_UnmarkObjects_Test>>(TestFactoryImpl::<
                    SweeperTest_UnmarkObjects_Test,
                >::internal_new_da630(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTest_UnmarkObjects_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SweeperTest::dtor(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_LazySweepingDuringAllocation_Test {
    pub base: SweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_LazySweepingDuringAllocation_Test_vtable {
    pub destroy: unsafe fn(*mut SweeperTest_LazySweepingDuringAllocation_Test),
    pub delete: unsafe fn(*mut SweeperTest_LazySweepingDuringAllocation_Test),
    pub SetUp: unsafe fn(*mut SweeperTest_LazySweepingDuringAllocation_Test),
    pub TearDown: unsafe fn(*mut SweeperTest_LazySweepingDuringAllocation_Test),
    pub TestBody: unsafe fn(*mut SweeperTest_LazySweepingDuringAllocation_Test),
    pub Setup: unsafe fn(*mut SweeperTest_LazySweepingDuringAllocation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SweeperTest_LazySweepingDuringAllocation_Test_VTABLE: rt::Const<(
    rt::VTable<SweeperTest_LazySweepingDuringAllocation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTest_LazySweepingDuringAllocation_Test_vtable {
        destroy: SweeperTest_LazySweepingDuringAllocation_Test::dtor,
        delete: |p0| unsafe {
            SweeperTest_LazySweepingDuringAllocation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SweeperTest_LazySweepingDuringAllocation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SweeperTest_LazySweepingDuringAllocation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SweeperTest::ctor(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SweeperTest_LazySweepingDuringAllocation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // The test allocates objects in such a way that the object with its header is
        // power of two. This is to make sure that if there is some padding at the end
        // of the page, it will go to a different freelist bucket. To get that,
        // subtract vptr and object-header-size from a power-of-two.
        // This test expects each page contain at least 2 objects.
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        let mut first_page = vector_8f3c::new();
        let _first_page = rt::guard(&raw mut first_page);
        {
            rt::temp!(t_1, BasicPersistent_GCed_240_StrongPersistentPolicy);
            BasicPersistent_GCed_240_StrongPersistentPolicy::ctor_GCed_240_ptr(
                t_1.p(),
                MakeGarbageCollected_GCed_240(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0743a.p() }),
            );
            vector_8f3c::push_back_BasicPersistent_GCed_240_StrongPersistentPolicy_ref(&raw mut first_page, t_1.live());
        }
        let expected_address_on_first_page =
            MakeGarbageCollected_GCed_240(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        for _ in 2..SweeperTest_LazySweepingDuringAllocation_Test_TestBody_kObjectsPerPage {
            {
                rt::temp!(t_2, BasicPersistent_GCed_240_StrongPersistentPolicy);
                BasicPersistent_GCed_240_StrongPersistentPolicy::ctor_GCed_240_ptr(
                    t_2.p(),
                    MakeGarbageCollected_GCed_240(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_31f0b.p() }),
                );
                vector_8f3c::push_back_BasicPersistent_GCed_240_StrongPersistentPolicy_ref(
                    &raw mut first_page,
                    t_2.live(),
                );
            }
        }
        let mut second_page = vector_8f3c::new();
        let _second_page = rt::guard(&raw mut second_page);
        {
            rt::temp!(t_3, BasicPersistent_GCed_240_StrongPersistentPolicy);
            BasicPersistent_GCed_240_StrongPersistentPolicy::ctor_GCed_240_ptr(
                t_3.p(),
                MakeGarbageCollected_GCed_240(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8c16b.p() }),
            );
            vector_8f3c::push_back_BasicPersistent_GCed_240_StrongPersistentPolicy_ref(
                &raw mut second_page,
                t_3.live(),
            );
        }
        let expected_address_on_second_page =
            MakeGarbageCollected_GCed_240(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        for _ in 2..SweeperTest_LazySweepingDuringAllocation_Test_TestBody_kObjectsPerPage {
            {
                rt::temp!(t_4, BasicPersistent_GCed_240_StrongPersistentPolicy);
                BasicPersistent_GCed_240_StrongPersistentPolicy::ctor_GCed_240_ptr(
                    t_4.p(),
                    MakeGarbageCollected_GCed_240(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_09387.p() }),
                );
                vector_8f3c::push_back_BasicPersistent_GCed_240_StrongPersistentPolicy_ref(
                    &raw mut second_page,
                    t_4.live(),
                );
            }
        }
        rt::local!(no_concurrent_sweep_scope, TestPlatform_DisableBackgroundTasksScope);
        TestPlatform_DisableBackgroundTasksScope::ctor(
            no_concurrent_sweep_scope,
            rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get(),
        );
        let _no_concurrent_sweep_scope = rt::guard(no_concurrent_sweep_scope);
        *g_destructor_callcount.p() = 0;
        Heap::CollectGarbage(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)),
            SweeperTest_LazySweepingDuringAllocation_Test_TestBody_config,
        );
        // Incremental sweeping is active and the space should have two pages with
        // no room for an additional GCedObject. Allocating a new GCedObject should
        // trigger sweeping. All objects other than the 2nd object on each page are
        // marked. Lazy sweeping on allocation should reclaim the object on one of
        // the pages and reuse its memory. The object on the other page should remain
        // un-reclaimed. To confirm: the newly object will be allcoated at one of the
        // expected addresses and the GCedObject destructor is only called once.
        let new_object1 =
            MakeGarbageCollected_GCed_240(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &1,
                g_destructor_callcount.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        328,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    new_object1 == expected_address_on_first_page || new_object1 == expected_address_on_second_page,
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        330,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"(new_object1 == expected_address_on_first_page) || (new_object1 == expected_address_on_second_page)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        // Allocating again should reclaim the other unmarked object and reuse its
        // memory. The destructor will be called again and the new object will be
        // allocated in one of the expected addresses but not the same one as before.
        let new_object2 =
            MakeGarbageCollected_GCed_240(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &2,
                g_destructor_callcount.p(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        336,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    new_object2 == expected_address_on_first_page || new_object2 == expected_address_on_second_page,
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, basic_string<i8>);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        338,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_18.p(), &raw const gtest_are_.assertion_result, c"(new_object2 == expected_address_on_first_page) || (new_object2 == expected_address_on_second_page)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_e55d7::<GCed<240>>(
                &raw mut gtest_ar,
                c"new_object1".as_ptr(),
                c"new_object2".as_ptr(),
                &raw const new_object1,
                &raw const new_object2,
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        339,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
    }
}

pub static SweeperTest_LazySweepingDuringAllocation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SweeperTest_LazySweepingDuringAllocation_Test_test_info_() {
    *SweeperTest_LazySweepingDuringAllocation_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a035);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LazySweepingDuringAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    277,
                );
                t_2.live()
            },
            GetTypeId_SweeperTest(),
            SuiteApiResolver::<SweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                277,
            ),
            SuiteApiResolver::<SweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                277,
            ),
            unique_ptr_a035::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SweeperTest_LazySweepingDuringAllocation_Test>>(
                    TestFactoryImpl::<SweeperTest_LazySweepingDuringAllocation_Test>::internal_new_cade4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTest_LazySweepingDuringAllocation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SweeperTest::dtor(this as *mut SweeperTest); }
}

pub const SweeperTest_LazySweepingDuringAllocation_Test_TestBody_kObjectsPerPage: usize = 503;

pub const SweeperTest_LazySweepingDuringAllocation_Test_TestBody_config: GCConfig = GCConfig {
    collection_type: collection_type::kMajor,
    stack_state: embedder_stack_state::kNoHeapPointers,
    marking_type: heap_marking_type::kAtomic,
    sweeping_type: heap_sweeping_type::kIncrementalAndConcurrent,
    free_memory_handling: free_memory_handling::kRetainMemory,
    is_forced_gc: marking_config_is_forced_gc::kNotForced,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_LazySweepingNormalPages_Test {
    pub base: SweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_LazySweepingNormalPages_Test_vtable {
    pub destroy: unsafe fn(*mut SweeperTest_LazySweepingNormalPages_Test),
    pub delete: unsafe fn(*mut SweeperTest_LazySweepingNormalPages_Test),
    pub SetUp: unsafe fn(*mut SweeperTest_LazySweepingNormalPages_Test),
    pub TearDown: unsafe fn(*mut SweeperTest_LazySweepingNormalPages_Test),
    pub TestBody: unsafe fn(*mut SweeperTest_LazySweepingNormalPages_Test),
    pub Setup: unsafe fn(*mut SweeperTest_LazySweepingNormalPages_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SweeperTest_LazySweepingNormalPages_Test_VTABLE: rt::Const<(
    rt::VTable<SweeperTest_LazySweepingNormalPages_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTest_LazySweepingNormalPages_Test_vtable {
        destroy: SweeperTest_LazySweepingNormalPages_Test::dtor,
        delete: |p0| unsafe {
            SweeperTest_LazySweepingNormalPages_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SweeperTest_LazySweepingNormalPages_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SweeperTest_LazySweepingNormalPages_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SweeperTest::ctor(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SweeperTest_LazySweepingNormalPages_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        344,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        346,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        cppgc_MakeGarbageCollected_GCed_8_AllocationHandle_ref_336_6cd51(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        Heap::CollectGarbage(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)),
            SweeperTest_LazySweepingNormalPages_Test_TestBody_config,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        356,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        cppgc_MakeGarbageCollected_GCed_8_AllocationHandle_ref_336_6cd51(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &1,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        358,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &2,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        360,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static SweeperTest_LazySweepingNormalPages_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SweeperTest_LazySweepingNormalPages_Test_test_info_() {
    *SweeperTest_LazySweepingNormalPages_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_51f7_851f7);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"LazySweepingNormalPages".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        342,
                    );
                    t_2.live()
                },
                GetTypeId_SweeperTest(),
                SuiteApiResolver::<SweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                    c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                    342,
                ),
                SuiteApiResolver::<SweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                    c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                    342,
                ),
                __Cr_unique_ptr_51f7_851f7::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SweeperTest_LazySweepingNormalPages_Test>>(
                        TestFactoryImpl::<SweeperTest_LazySweepingNormalPages_Test>::internal_new_72b07(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SweeperTest_LazySweepingNormalPages_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SweeperTest::dtor(this as *mut SweeperTest); }
}

pub const SweeperTest_LazySweepingNormalPages_Test_TestBody_config: GCConfig = GCConfig {
    collection_type: collection_type::kMajor,
    stack_state: embedder_stack_state::kNoHeapPointers,
    marking_type: heap_marking_type::kAtomic,
    sweeping_type: heap_sweeping_type::kIncremental,
    free_memory_handling: free_memory_handling::kRetainMemory,
    is_forced_gc: marking_config_is_forced_gc::kNotForced,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocatingFinalizer {
    pub allocation_handle_: *mut AllocationHandle,
}

impl AllocatingFinalizer {
    #[inline]
    pub unsafe fn new(allocation_handle: *mut AllocationHandle) -> Self {
        Self { allocation_handle_: allocation_handle }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        cppgc_MakeGarbageCollected_GCed_8_AllocationHandle_ref_336_6cd51((*this).allocation_handle_);
        *AllocatingFinalizer_destructor_callcount_.p() =
            (*AllocatingFinalizer_destructor_callcount_.p()).wrapping_add(1);
    }
}

pub static AllocatingFinalizer_destructor_callcount_: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_AllocationDuringFinalizationIsNotSwept_Test {
    pub base: SweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_AllocationDuringFinalizationIsNotSwept_Test_vtable {
    pub destroy: unsafe fn(*mut SweeperTest_AllocationDuringFinalizationIsNotSwept_Test),
    pub delete: unsafe fn(*mut SweeperTest_AllocationDuringFinalizationIsNotSwept_Test),
    pub SetUp: unsafe fn(*mut SweeperTest_AllocationDuringFinalizationIsNotSwept_Test),
    pub TearDown: unsafe fn(*mut SweeperTest_AllocationDuringFinalizationIsNotSwept_Test),
    pub TestBody: unsafe fn(*mut SweeperTest_AllocationDuringFinalizationIsNotSwept_Test),
    pub Setup: unsafe fn(
        *mut SweeperTest_AllocationDuringFinalizationIsNotSwept_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SweeperTest_AllocationDuringFinalizationIsNotSwept_Test_VTABLE: rt::Const<(
    rt::VTable<SweeperTest_AllocationDuringFinalizationIsNotSwept_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTest_AllocationDuringFinalizationIsNotSwept_Test_vtable {
        destroy: SweeperTest_AllocationDuringFinalizationIsNotSwept_Test::dtor,
        delete: |p0| unsafe {
            SweeperTest_AllocationDuringFinalizationIsNotSwept_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SweeperTest_AllocationDuringFinalizationIsNotSwept_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SweeperTest_AllocationDuringFinalizationIsNotSwept_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SweeperTest::ctor(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SweeperTest_AllocationDuringFinalizationIsNotSwept_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        *AllocatingFinalizer_destructor_callcount_.p() = 0;
        *g_destructor_callcount.p() = 0;
        MakeGarbageCollected_ce3b(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"AllocatingFinalizer::destructor_callcount_".as_ptr(),
                &0,
                AllocatingFinalizer_destructor_callcount_.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        387,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                g_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        388,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static SweeperTest_AllocationDuringFinalizationIsNotSwept_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SweeperTest_AllocationDuringFinalizationIsNotSwept_Test_test_info_() {
    *SweeperTest_AllocationDuringFinalizationIsNotSwept_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6b14);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocationDuringFinalizationIsNotSwept".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    381,
                );
                t_2.live()
            },
            GetTypeId_SweeperTest(),
            SuiteApiResolver::<SweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver::<SweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                381,
            ),
            unique_ptr_6b14::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SweeperTest_AllocationDuringFinalizationIsNotSwept_Test>>(
                    TestFactoryImpl::<SweeperTest_AllocationDuringFinalizationIsNotSwept_Test>::internal_new_6c5cf(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTest_AllocationDuringFinalizationIsNotSwept_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SweeperTest::dtor(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_DiscardingNormalPageMemory_Test {
    pub base: SweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_DiscardingNormalPageMemory_Test_vtable {
    pub destroy: unsafe fn(*mut SweeperTest_DiscardingNormalPageMemory_Test),
    pub delete: unsafe fn(*mut SweeperTest_DiscardingNormalPageMemory_Test),
    pub SetUp: unsafe fn(*mut SweeperTest_DiscardingNormalPageMemory_Test),
    pub TearDown: unsafe fn(*mut SweeperTest_DiscardingNormalPageMemory_Test),
    pub TestBody: unsafe fn(*mut SweeperTest_DiscardingNormalPageMemory_Test),
    pub Setup: unsafe fn(*mut SweeperTest_DiscardingNormalPageMemory_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SweeperTest_DiscardingNormalPageMemory_Test_VTABLE: rt::Const<(
    rt::VTable<SweeperTest_DiscardingNormalPageMemory_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTest_DiscardingNormalPageMemory_Test_vtable {
        destroy: SweeperTest_DiscardingNormalPageMemory_Test::dtor,
        delete: |p0| unsafe {
            SweeperTest_DiscardingNormalPageMemory_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SweeperTest_DiscardingNormalPageMemory_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SweeperTest_DiscardingNormalPageMemory_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SweeperTest::ctor(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SweeperTest_DiscardingNormalPageMemory_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !Sweeper::CanDiscardMemory() {
            return;
        }
        // Test ensures that free list payload is discarded and accounted for on page
        // level.
        let holder = cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_84f10(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        TestWithHeap::ConservativeMemoryDiscardingGC(&raw mut (*this).base.base);
        let page = BasePage::internal_FromPayload_void_ptr_18f29(holder as *mut rt::c_void);
        // Assume the `holder` object is the first on the page for simplifying exact
        // discarded count.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_void_ptr_ref::<GCed<1>>(
                &raw mut gtest_ar,
                c"static_cast<void*>(page->PayloadStart() + sizeof(HeapObjectHeader))".as_ptr(),
                c"holder".as_ptr(),
                &(BasePage::PayloadStart(page).add(size_of::<HeapObjectHeader>()) as *mut rt::c_void),
                &raw const holder,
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        402,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        // No other object on the page is live.
        let free_list_payload_start = BasePage::PayloadStart(page)
            .add(HeapObjectHeader::AllocatedSize_0(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                holder as *mut rt::c_void,
            )))
            .add(size_of::<usize>());
        let this_4 = TestWithPlatform::GetPlatform(&raw const (*this).base.base.base) as *mut DefaultPlatform;
        let this_5 = DefaultPlatform::GetPageAllocator(this_4);
        let start = RoundUp_usize(
            free_list_payload_start as usize,
            ((**(this_5 as *const *const PageAllocator_vtable)).CommitPageSize)(this_5) as isize,
        );
        let end = RoundDown_usize(BasePage::PayloadEnd(page) as usize, {
            let this_6 = TestWithPlatform::GetPlatform(&raw const (*this).base.base.base) as *mut DefaultPlatform;
            let this_7 = DefaultPlatform::GetPageAllocator(this_6);
            ((**(this_7 as *const *const PageAllocator_vtable)).CommitPageSize)(this_7)
        } as isize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_usize_usize(
                &raw mut gtest_ar,
                c"end".as_ptr(),
                c"start".as_ptr(),
                &raw const end,
                &raw const start,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        413,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"page->discarded_memory()".as_ptr(),
                c"end - start".as_ptr(),
                &BasePage::discarded_memory(page),
                &end.wrapping_sub(start),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        414,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static SweeperTest_DiscardingNormalPageMemory_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SweeperTest_DiscardingNormalPageMemory_Test_test_info_() {
    *SweeperTest_DiscardingNormalPageMemory_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d6c7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DiscardingNormalPageMemory".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    391,
                );
                t_2.live()
            },
            GetTypeId_SweeperTest(),
            SuiteApiResolver::<SweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<SweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                391,
            ),
            unique_ptr_d6c7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SweeperTest_DiscardingNormalPageMemory_Test>>(
                    TestFactoryImpl::<SweeperTest_DiscardingNormalPageMemory_Test>::internal_new_067ee(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTest_DiscardingNormalPageMemory_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SweeperTest::dtor(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Holder {
    pub ref_: BasicCrossThreadPersistent_GCed_1_85ff,
    pub weak_ref: BasicCrossThreadPersistent_GCed_1_1c30,
}

impl Holder {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            ref_: BasicCrossThreadPersistent_GCed_1_85ff::new(SourceLocation::Current(source_location {
                __ptr_: __Cr_source_location___impl_value_1b023.p(),
            })),
            weak_ref: BasicCrossThreadPersistent_GCed_1_1c30::new(SourceLocation::Current(source_location {
                __ptr_: __Cr_source_location___impl_value_1b023.p(),
            })),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_161_bfa59::<GCed<1>, StrongCrossThreadPersistentPolicy>(
                    &raw mut (*this).ref_,
                ),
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
                            __data_: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        427,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ref".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_161_bfa59::<GCed<1>, WeakCrossThreadPersistentPolicy>(
                    &raw mut (*this).weak_ref,
                ),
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
                            __data_: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        428,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak_ref".as_ptr(),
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
        *Holder_destructor_callcount.p() = (*Holder_destructor_callcount.p()).wrapping_add(1);
        BasicCrossThreadPersistent_GCed_1_1c30::internal_dtor_7466d(&raw mut (*this).weak_ref);
        BasicCrossThreadPersistent_GCed_1_85ff::internal_dtor_cf0ff(&raw mut (*this).ref_);
    }
}

pub static Holder_destructor_callcount: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test {
    pub base: SweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test_vtable {
    pub destroy: unsafe fn(*mut SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test),
    pub delete: unsafe fn(*mut SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test),
    pub SetUp: unsafe fn(*mut SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test),
    pub TearDown: unsafe fn(*mut SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test),
    pub TestBody: unsafe fn(*mut SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test),
    pub Setup: unsafe fn(
        *mut SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test_VTABLE: rt::Const<(
    rt::VTable<SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test_vtable {
        destroy: SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test::dtor,
        delete: |p0| unsafe {
            SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SweeperTest::ctor(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        *Holder_destructor_callcount.p() = 0;
        let holder = cppgc_MakeGarbageCollected_Holder_AllocationHandle_ref_336_ff47f(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let mut remote_heap: __Cr_unique_ptr_Heap_f7447 = {
            rt::temp!(t_2, shared_ptr<TestPlatform>);
            rt::temp!(t_1, Heap_HeapOptions);
            *t_2.p() = TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base);
            crate::include::cppgc::heap::Heap::Create(<shared_ptr<Platform>>::new_TestPlatform_0_418(t_2.live()), {
                Heap_HeapOptions::Default_(t_1.p());
                t_1.live()
            })
        };
        let _remote_heap = rt::guard(&raw mut remote_heap);
        // The case below must be able to clear both, the CTP and WCTP.
        BasicCrossThreadPersistent_GCed_1_85ff::internal_op_assign_GCed_1_ptr_68500(
            &raw mut (*holder).ref_,
            cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_84f10(
                crate::include::cppgc::heap::Heap::GetAllocationHandle(remote_heap.op_arrow()),
            ),
        );
        BasicCrossThreadPersistent_GCed_1_1c30::internal_op_assign_GCed_1_ptr_1e19f(
            &raw mut (*holder).weak_ref,
            cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_84f10(
                crate::include::cppgc::heap::Heap::GetAllocationHandle(remote_heap.op_arrow()),
            ),
        );
        rt::local!(no_concurrent_sweep_scope, TestPlatform_DisableBackgroundTasksScope);
        TestPlatform_DisableBackgroundTasksScope::ctor(
            no_concurrent_sweep_scope,
            rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get(),
        );
        let _no_concurrent_sweep_scope = rt::guard(no_concurrent_sweep_scope);
        Heap::CollectGarbage(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)),
            GCConfig {
                collection_type: collection_type::kMajor,
                stack_state: embedder_stack_state::kNoHeapPointers,
                marking_type: heap_marking_type::kAtomic,
                sweeping_type: heap_sweeping_type::kIncrementalAndConcurrent,
                free_memory_handling: free_memory_handling::kRetainMemory,
                is_forced_gc: marking_config_is_forced_gc::kNotForced,
            },
        );
        // `holder` is unreachable (as the stack is not scanned) and will be
        // reclaimed. Its payload memory is generally poisoned at this point. The
        // CrossThreadPersistent slot should be unpoisoned.

        // Terminate the remote heap which should also clear `holder->ref`. The slot
        // for `ref` should have been unpoisoned by the GC.
        HeapBase::Terminate(Heap::internal_From_Heap_ptr_ec67b(remote_heap.get()) as *mut HeapBase);
        // Finish the sweeper which will find the CrossThreadPersistent in cleared
        // state.
        Sweeper::FinishIfRunning(HeapBase::sweeper(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
            &raw const (*this).base.base,
        )) as *mut HeapBase));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Holder::destructor_callcount".as_ptr(),
                &1,
                Holder_destructor_callcount.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        469,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
    }
}

pub static SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test_test_info_() {
    *SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e6f8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CrossThreadPersistentCanBeClearedFromOtherThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    441,
                );
                t_2.live()
            },
            GetTypeId_SweeperTest(),
            SuiteApiResolver::<SweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                441,
            ),
            SuiteApiResolver::<SweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                441,
            ),
            unique_ptr_e6f8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test>,
                >(TestFactoryImpl::<
                    SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test,
                >::internal_new_1d3ff());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTest_CrossThreadPersistentCanBeClearedFromOtherThread_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SweeperTest::dtor(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test {
    pub base: SweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test_vtable {
    pub destroy: unsafe fn(*mut SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test),
    pub delete: unsafe fn(*mut SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test),
    pub SetUp: unsafe fn(*mut SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test),
    pub TearDown: unsafe fn(*mut SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test),
    pub TestBody: unsafe fn(*mut SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test),
    pub Setup: unsafe fn(
        *mut SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test_VTABLE: rt::Const<(
    rt::VTable<SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test_vtable {
        destroy: SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test::dtor,
        delete: |p0| unsafe {
            SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SweeperTest::ctor(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        *Holder_destructor_callcount.p() = 0;
        let holder = cppgc_MakeGarbageCollected_Holder_AllocationHandle_ref_336_ff47f(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let mut remote_heap: __Cr_unique_ptr_Heap_f7447 = {
            rt::temp!(t_2, shared_ptr<TestPlatform>);
            rt::temp!(t_1, Heap_HeapOptions);
            *t_2.p() = TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base);
            crate::include::cppgc::heap::Heap::Create(<shared_ptr<Platform>>::new_TestPlatform_0_418(t_2.live()), {
                Heap_HeapOptions::Default_(t_1.p());
                t_1.live()
            })
        };
        let _remote_heap = rt::guard(&raw mut remote_heap);
        BasicCrossThreadPersistent_GCed_1_1c30::internal_op_assign_GCed_1_ptr_1e19f(
            &raw mut (*holder).weak_ref,
            cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_84f10(
                crate::include::cppgc::heap::Heap::GetAllocationHandle(remote_heap.op_arrow()),
            ),
        );
        rt::local!(no_concurrent_sweep_scope, TestPlatform_DisableBackgroundTasksScope);
        TestPlatform_DisableBackgroundTasksScope::ctor(
            no_concurrent_sweep_scope,
            rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get(),
        );
        let _no_concurrent_sweep_scope = rt::guard(no_concurrent_sweep_scope);
        Heap::CollectGarbage(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)),
            SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test_TestBody_config,
        );
        // `holder` is unreachable (as the stack is not scanned) and will be
        // reclaimed. Its payload memory is generally poisoned at this point. The
        // WeakCrossThreadPersistent slot should be unpoisoned during clearing.

        // GC in the remote heap should also clear `holder->weak_ref`. The slot for
        // `weak_ref` should be unpoisoned by the GC.
        Heap::CollectGarbage(
            Heap::internal_From_Heap_ptr_ec67b(remote_heap.get()),
            GCConfig {
                collection_type: collection_type::kMajor,
                stack_state: embedder_stack_state::kNoHeapPointers,
                marking_type: heap_marking_type::kAtomic,
                sweeping_type: heap_sweeping_type::kAtomic,
                free_memory_handling: free_memory_handling::kRetainMemory,
                is_forced_gc: marking_config_is_forced_gc::kNotForced,
            },
        );
        // Finish the sweeper which will find the CrossThreadPersistent in cleared
        // state.
        Sweeper::FinishIfRunning(HeapBase::sweeper(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
            &raw const (*this).base.base,
        )) as *mut HeapBase));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Holder::destructor_callcount".as_ptr(),
                &1,
                Holder_destructor_callcount.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        501,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
    }
}

pub static SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test_test_info_() {
    *SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6fa6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakCrossThreadPersistentCanBeClearedFromOtherThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    472,
                );
                t_2.live()
            },
            GetTypeId_SweeperTest(),
            SuiteApiResolver::<SweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                472,
            ),
            SuiteApiResolver::<SweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                472,
            ),
            unique_ptr_6fa6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test>,
                >(TestFactoryImpl::<
                    SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test,
                >::internal_new_4177a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SweeperTest::dtor(this as *mut SweeperTest); }
}

pub const SweeperTest_WeakCrossThreadPersistentCanBeClearedFromOtherThread_Test_TestBody_config: GCConfig = GCConfig {
    collection_type: collection_type::kMajor,
    stack_state: embedder_stack_state::kNoHeapPointers,
    marking_type: heap_marking_type::kAtomic,
    sweeping_type: heap_sweeping_type::kIncrementalAndConcurrent,
    free_memory_handling: free_memory_handling::kRetainMemory,
    is_forced_gc: marking_config_is_forced_gc::kNotForced,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test {
    pub base: SweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test_vtable {
    pub destroy: unsafe fn(*mut SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test),
    pub delete: unsafe fn(*mut SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test),
    pub SetUp: unsafe fn(*mut SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test),
    pub TearDown: unsafe fn(*mut SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test),
    pub TestBody: unsafe fn(*mut SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test),
    pub Setup: unsafe fn(
        *mut SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test_VTABLE: rt::Const<(
    rt::VTable<SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test_vtable {
        destroy: SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test::dtor,
        delete: |p0| unsafe {
            SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SweeperTest::ctor(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // The test allocates the following layout:
        // |--object-A--|-object-B-|--object-A--|---free-space---|
        // Objects A are reachable, whereas object B is not. sizeof(B) is smaller than
        // that of A. The test starts garbage-collection with lazy sweeping, then
        // tries to allocate object A, expecting the allocation to end up on the same
        // page at the free-space.
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        // Allocate the layout.
        rt::local!(a1, BasicPersistent_GCed_256_StrongPersistentPolicy);
        BasicPersistent_GCed_256_StrongPersistentPolicy::ctor_GCed_256_ptr(
            a1,
            MakeGarbageCollected_GCed_256(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_028f3.p() }),
        );
        let _a1 = rt::guard(a1);
        MakeGarbageCollected_GCed_240(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        rt::local!(a2, BasicPersistent_GCed_256_StrongPersistentPolicy);
        BasicPersistent_GCed_256_StrongPersistentPolicy::ctor_GCed_256_ptr(
            a2,
            MakeGarbageCollected_GCed_256(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_94768.p() }),
        );
        let _a2 = rt::guard(a2);
        let free_space_start: *const u8 = {
            let mut t_1 = rt::room!(ObjectView<0>);
            ObjectView::<0>::internal_ctor_HeapObjectHeader_ref_f0515(
                &raw mut t_1,
                HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                    BasicPersistent_GCed_256_StrongPersistentPolicy::internal_Get_const_4bcfd(a2) as *mut rt::c_void,
                ),
            );
            ObjectView::<0>::End(&raw mut t_1)
        };
        // Start the GC without sweeping.
        rt::local!(no_concurrent_sweep_scope, TestPlatform_DisableBackgroundTasksScope);
        TestPlatform_DisableBackgroundTasksScope::ctor(
            no_concurrent_sweep_scope,
            rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get(),
        );
        let _no_concurrent_sweep_scope = rt::guard(no_concurrent_sweep_scope);
        Heap::CollectGarbage(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)),
            SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test_TestBody_config,
        );
        // Allocate and sweep.
        let allocated_after_sweeping =
            MakeGarbageCollected_GCed_256(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base))
                as *const GCed<256>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_u8_ptr_const_u8_ptr(
                &raw mut gtest_ar,
                c"free_space_start".as_ptr(),
                c"reinterpret_cast<ConstAddress>( &HeapObjectHeader::FromObject(allocated_after_sweeping))".as_ptr(),
                &raw const free_space_start,
                &(HeapObjectHeader::internal_FromObject_void_ptr_b0838(allocated_after_sweeping as *const rt::c_void)
                    as *const u8),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        537,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

pub static SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test_test_info_() {
    *SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9267);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SweepOnAllocationTakeLastFreeListEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    504,
                );
                t_2.live()
            },
            GetTypeId_SweeperTest(),
            SuiteApiResolver::<SweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                504,
            ),
            SuiteApiResolver::<SweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                504,
            ),
            unique_ptr_9267::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test>>(
                    TestFactoryImpl::<SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test>::internal_new_a8d69(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SweeperTest::dtor(this as *mut SweeperTest); }
}

pub const SweeperTest_SweepOnAllocationTakeLastFreeListEntry_Test_TestBody_config: GCConfig = GCConfig {
    collection_type: collection_type::kMajor,
    stack_state: embedder_stack_state::kNoHeapPointers,
    marking_type: heap_marking_type::kAtomic,
    sweeping_type: heap_sweeping_type::kIncrementalAndConcurrent,
    free_memory_handling: free_memory_handling::kRetainMemory,
    is_forced_gc: marking_config_is_forced_gc::kNotForced,
};
