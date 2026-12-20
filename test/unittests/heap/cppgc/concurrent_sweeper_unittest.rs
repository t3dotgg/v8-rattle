// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc

use crate::include::cppgc::common::embedder_stack_state;
use crate::include::cppgc::default_platform::DefaultPlatform;
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::heap::{heap_marking_type, heap_sweeping_type};
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_platform::task_priority;
use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_a6d55;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_bf47_2bf47, __Cr_unique_ptr_cb84_7cb84, make_unique_T_712, unique_ptr_2038, unique_ptr_417d,
    unique_ptr_4245, unique_ptr_f482, unique_ptr_f63e,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_BasePage_ptr_d6b5};
use crate::lib::__vector::vector::vector_void_ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::set::set_BasePage_ptr;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::platform::platform::OS;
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
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_LargeFinalizable, MakeGarbageCollected_LargeNonFinalizable,
    MakeGarbageCollected_NormalFinalizable, MakeGarbageCollected_NormalNonFinalizable,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperNE_c566;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_ConcurrentSweeperTest;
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
pub struct Finalizable_vtable<const Size: usize> {
    pub destroy: unsafe fn(*mut Finalizable<Size>),
    pub delete: unsafe fn(*mut Finalizable<Size>),
    pub Trace: unsafe fn(*const Finalizable<Size>, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Finalizable<const Size: usize> {
    pub vptr: *const rt::Table,
    pub array_: [i8; Size],
    pub creation_thread_: i32,
}

pub static LargeFinalizable_VTABLE: rt::Const<(rt::VTable<Finalizable_vtable<131072>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Finalizable_vtable::<131072> {
            destroy: Finalizable::<131072>::local_dtor_486ba,
            delete: |p0| unsafe {
                Finalizable::<131072>::local_dtor_486ba(p0);
                GarbageCollected::<Finalizable<131072>>::op_delete(p0 as *mut rt::c_void);
            },
            Trace: Finalizable::<131072>::local_Trace_Visitor_ptr_const_99b56,
        },
    },));

pub static NormalFinalizable_VTABLE: rt::Const<(rt::VTable<Finalizable_vtable<32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Finalizable_vtable::<32> {
        destroy: Finalizable::<32>::local_dtor_86bdd,
        delete: |p0| unsafe {
            Finalizable::<32>::local_dtor_86bdd(p0);
            GarbageCollected::<Finalizable<32>>::op_delete(p0 as *mut rt::c_void);
        },
        Trace: Finalizable::<32>::local_Trace_Visitor_ptr_const_7c9b0,
    },
},));

impl Finalizable<131072> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const LargeFinalizable_VTABLE.0.0.slots as *const rt::Table;
        (*this).creation_thread_ = OS::GetCurrentThreadId();
    }

    #[inline]
    pub unsafe fn local_dtor_486ba(this: *mut Self) {
        (*this).vptr = &raw const LargeFinalizable_VTABLE.0.0.slots as *const rt::Table;
        *g_destructor_callcount.p() = (*g_destructor_callcount.p()).wrapping_add(1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"creation_thread_".as_ptr(),
                c"v8::base::OS::GetCurrentThreadId()".as_ptr(),
                &raw const (*this).creation_thread_,
                &OS::GetCurrentThreadId(),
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
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_99b56(this: *const Self, p1: *mut Visitor) {}
}

impl Finalizable<32> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const NormalFinalizable_VTABLE.0.0.slots as *const rt::Table,
            array_: rt::room!([i8; 32]),
            creation_thread_: OS::GetCurrentThreadId(),
        }
    }

    #[inline]
    pub unsafe fn local_dtor_86bdd(this: *mut Self) {
        (*this).vptr = &raw const NormalFinalizable_VTABLE.0.0.slots as *const rt::Table;
        *g_destructor_callcount.p() = (*g_destructor_callcount.p()).wrapping_add(1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"creation_thread_".as_ptr(),
                c"v8::base::OS::GetCurrentThreadId()".as_ptr(),
                &raw const (*this).creation_thread_,
                &OS::GetCurrentThreadId(),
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
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_7c9b0(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonFinalizable_vtable<const Size: usize> {
    pub Trace: unsafe fn(*const NonFinalizable<Size>, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonFinalizable<const Size: usize> {
    pub vptr: *const rt::Table,
    pub array_: [i8; Size],
    pub padding_to_make_size_the_same_as_finalizible_: i32,
}

pub static LargeNonFinalizable_VTABLE: rt::Const<(rt::VTable<NonFinalizable_vtable<131072>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NonFinalizable_vtable::<131072> { Trace: NonFinalizable::<131072>::local_Trace_Visitor_ptr_const_3e1a7 },
    },));

impl NonFinalizable<131072> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const LargeNonFinalizable_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_3e1a7(this: *const Self, p1: *mut Visitor) {}
}

pub static NormalNonFinalizable_VTABLE: rt::Const<(rt::VTable<NonFinalizable_vtable<32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NonFinalizable_vtable::<32> { Trace: NonFinalizable::<32>::local_Trace_Visitor_ptr_const_2c207 },
    },));

impl NonFinalizable<32> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const NormalNonFinalizable_VTABLE.0.0.slots as *const rt::Table,
            array_: [0; 32],
            padding_to_make_size_the_same_as_finalizible_: 0,
        }
    }

    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_2c207(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTest_vtable {
    pub destroy: unsafe fn(*mut ConcurrentSweeperTest),
    pub delete: unsafe fn(*mut ConcurrentSweeperTest),
    pub SetUp: unsafe fn(*mut ConcurrentSweeperTest),
    pub TearDown: unsafe fn(*mut ConcurrentSweeperTest),
    pub TestBody: unsafe fn(*mut ConcurrentSweeperTest),
    pub Setup: unsafe fn(*mut ConcurrentSweeperTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentSweeperTest_VTABLE: rt::Const<(rt::VTable<ConcurrentSweeperTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentSweeperTest_vtable {
            destroy: ConcurrentSweeperTest::dtor,
            delete: |p0| unsafe {
                ConcurrentSweeperTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ConcurrentSweeperTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const ConcurrentSweeperTest_VTABLE.0.0.slots as *const rt::Table;
        *g_destructor_callcount.p() = 0;
    }

    #[inline]
    pub unsafe fn StartSweeping(this: *mut Self) {
        let heap = Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap));
        TestWithHeap::ResetLinearAllocationBuffers(this as *mut TestWithHeap);
        // Pretend do finish marking as StatsCollector verifies that Notify*
        // methods are called in the right order.
        StatsCollector::NotifyMarkingStarted(
            HeapBase::stats_collector(heap as *mut HeapBase),
            collection_type::kMajor,
            heap_marking_type::kAtomic,
            marking_config_is_forced_gc::kNotForced,
        );
        StatsCollector::NotifyMarkingCompleted(HeapBase::stats_collector(heap as *mut HeapBase), 0);
        let sweeper = HeapBase::sweeper(heap as *mut HeapBase);
        let sweeping_config = SweepingConfig {
            sweeping_type: heap_sweeping_type::kIncrementalAndConcurrent,
            compactable_space_handling: sweeping_config_compactable_space_handling::kSweep,
            free_memory_handling: free_memory_handling::kRetainMemory,
        };
        Sweeper::Start(sweeper, sweeping_config);
    }

    #[inline]
    pub unsafe fn WaitForConcurrentSweeping(this: *mut Self) {
        let heap = Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap));
        let sweeper = HeapBase::sweeper(heap as *mut HeapBase);
        Sweeper::WaitForConcurrentSweepingForTesting(sweeper);
    }

    #[inline]
    pub unsafe fn FinishSweeping(this: *mut Self) {
        let heap = Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap));
        let sweeper = HeapBase::sweeper(heap as *mut HeapBase);
        Sweeper::FinishIfRunning(sweeper);
    }

    #[inline]
    pub unsafe fn CheckFreeListEntries(this: *mut Self, objects: *const vector_void_ptr) {
        let heap =
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap)) as *const Heap;
        let backend = HeapBase::page_backend_const(heap as *const HeapBase);
        for object in rt::values(vector_void_ptr::begin_const(objects).__i_, vector_void_ptr::end_const(objects).__i_) {
            // The corresponding page could be removed.
            if PageBackend::Lookup(backend, object as *const u8).is_null() {
                continue;
            }
            let header = BasePage::internal_TryObjectHeaderFromInnerAddress_void_ptr_const_73f94(
                BasePage::internal_FromPayload_void_ptr_18f29(object),
                object,
            ) as *const HeapObjectHeader;
            // TryObjectHeaderFromInnerAddress returns nullptr for freelist entries.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<HeapObjectHeader>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"header".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    header,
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
                            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            116,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn PageInBackend(this: *mut Self, page: *const BasePage) -> bool {
        let heap =
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap)) as *const Heap;
        let backend = HeapBase::page_backend_const(heap as *const HeapBase);
        !PageBackend::Lookup(backend, page as *const u8).is_null()
    }

    #[inline]
    pub unsafe fn FreeListContains(this: *mut Self, space: *const BaseSpace, objects: *const vector_void_ptr) -> bool {
        let heap =
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap)) as *const Heap;
        let backend = HeapBase::page_backend_const(heap as *const HeapBase);
        let freelist = NormalPageSpace::free_list_const(NormalPageSpace::internal_From_BaseSpace_ref_d7161(space));
        for object in rt::values(vector_void_ptr::begin_const(objects).__i_, vector_void_ptr::end_const(objects).__i_) {
            // The corresponding page could be removed.
            if PageBackend::Lookup(backend, object as *const u8).is_null() {
                continue;
            }
            if !FreeList::ContainsForTesting(freelist, FreeList_Block { address: object, size: 0 }) {
                return false;
            }
        }
        true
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test {
    pub base: ConcurrentSweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test),
    pub delete: unsafe fn(*mut ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test),
    pub SetUp: unsafe fn(*mut ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test),
    pub TearDown: unsafe fn(*mut ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test),
    pub TestBody: unsafe fn(*mut ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test_vtable {
        destroy: ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentSweeperTest::ctor(this as *mut ConcurrentSweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Non finalizable objects are swept right away.
        let unmarked_object =
            MakeGarbageCollected_NormalNonFinalizable(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        let marked_object =
            MakeGarbageCollected_NormalNonFinalizable(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        ConcurrentSweeperTest::MarkObject(this as *mut ConcurrentSweeperTest, marked_object as *mut rt::c_void);
        let page = BasePage::internal_FromPayload_void_ptr_18f29(unmarked_object as *mut rt::c_void);
        let space = BasePage::space(page);
        // The test requires objects to be allocated on the same page;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasePage>(
                &raw mut gtest_ar,
                c"page".as_ptr(),
                c"BasePage::FromPayload(marked_object)".as_ptr(),
                &raw const page,
                &BasePage::internal_FromPayload_void_ptr_18f29(marked_object as *mut rt::c_void),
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
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        ConcurrentSweeperTest::StartSweeping(this as *mut ConcurrentSweeperTest);
        // Wait for concurrent sweeping to finish.
        ConcurrentSweeperTest::WaitForConcurrentSweeping(this as *mut ConcurrentSweeperTest);
        let hoh = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(marked_object as *mut rt::c_void)
            as *const HeapObjectHeader;
        if HeapBase::generational_gc_supported(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
            &raw const (*this).base.base,
        )) as *const HeapBase)
        {
            // Check that the marked object is still marked.
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(hoh)),
                    expected_result: true,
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
                                __data_: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                                __size_: 62,
                                _of: std::marker::PhantomData,
                            },
                            174,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"hoh.IsMarked()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        } else {
            // Check that the marked object was unmarked.
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(hoh)),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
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
                                __data_: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                                __size_: 62,
                                _of: std::marker::PhantomData,
                            },
                            177,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"hoh.IsMarked()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
        }
        // Check that free list entries are created right away for non-finalizable
        // objects, but not immediately returned to the space's freelist.
        {
            let mut t_13 = rt::room!([*mut rt::c_void; 1]);
            rt::temp!(t_12, vector_void_ptr);
            vector_void_ptr::__Cr_ctor_T_494ed(
                t_12.p(),
                initializer_list::<*mut rt::c_void> {
                    __begin_: {
                        t_13 = [unmarked_object as *mut rt::c_void];
                        &raw const t_13
                    } as *const *mut rt::c_void,
                    __size_: 1,
                },
            );
            ConcurrentSweeperTest::CheckFreeListEntries(this as *mut ConcurrentSweeperTest, t_12.live());
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                let mut t_15 = rt::room!([*mut rt::c_void; 1]);
                rt::temp!(t_14, vector_void_ptr);
                vector_void_ptr::__Cr_ctor_T_494ed(
                    t_14.p(),
                    initializer_list::<*mut rt::c_void> {
                        __begin_: {
                            t_15 = [unmarked_object as *mut rt::c_void];
                            &raw const t_15
                        } as *const *mut rt::c_void,
                        __size_: 1,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ConcurrentSweeperTest::FreeListContains(
                        this as *mut ConcurrentSweeperTest,
                        space,
                        t_14.live(),
                    )),
                    expected_result: false,
                }
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        183,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FreeListContains(space, {unmarked_object})".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        ConcurrentSweeperTest::FinishSweeping(this as *mut ConcurrentSweeperTest);
        // Check that finalizable objects are swept and put into the freelist of the
        // corresponding space.
        {
            let mut gtest_are_: AssertionResultExpectation = {
                let mut t_21 = rt::room!([*mut rt::c_void; 1]);
                rt::temp!(t_20, vector_void_ptr);
                vector_void_ptr::__Cr_ctor_T_494ed(
                    t_20.p(),
                    initializer_list::<*mut rt::c_void> {
                        __begin_: {
                            t_21 = [unmarked_object as *mut rt::c_void];
                            &raw const t_21
                        } as *const *mut rt::c_void,
                        __size_: 1,
                    },
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ConcurrentSweeperTest::FreeListContains(
                        this as *mut ConcurrentSweeperTest,
                        space,
                        t_20.live(),
                    )),
                    expected_result: true,
                }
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
                            __data_: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        189,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FreeListContains(space, {unmarked_object})".as_ptr(),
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
    }
}

pub static ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test_test_info_() {
    *ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_bf47_2bf47);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConcurrentSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BackgroundSweepOfNormalPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ConcurrentSweeperTest(),
            SuiteApiResolver::<ConcurrentSweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                152,
            ),
            SuiteApiResolver::<ConcurrentSweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                152,
            ),
            __Cr_unique_ptr_bf47_2bf47::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test>>(
                    TestFactoryImpl::<ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test>::internal_new_a87e0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentSweeperTest_BackgroundSweepOfNormalPage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConcurrentSweeperTest::dtor(this as *mut ConcurrentSweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test {
    pub base: ConcurrentSweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test),
    pub delete: unsafe fn(*mut ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test),
    pub SetUp: unsafe fn(*mut ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test),
    pub TearDown: unsafe fn(*mut ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test),
    pub TestBody: unsafe fn(*mut ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test_vtable {
        destroy: ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentSweeperTest::ctor(this as *mut ConcurrentSweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Non finalizable objects are swept right away but the page is only returned
        // from the main thread.
        let unmarked_object =
            MakeGarbageCollected_LargeNonFinalizable(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        let marked_object =
            MakeGarbageCollected_LargeNonFinalizable(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        ConcurrentSweeperTest::MarkObject(this as *mut ConcurrentSweeperTest, marked_object as *mut rt::c_void);
        let unmarked_page = BasePage::internal_FromPayload_void_ptr_18f29(unmarked_object as *mut rt::c_void);
        let marked_page = BasePage::internal_FromPayload_void_ptr_18f29(marked_object as *mut rt::c_void);
        let space = BasePage::space(unmarked_page);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BaseSpace>(
                &raw mut gtest_ar,
                c"&space".as_ptr(),
                c"&marked_page->space()".as_ptr(),
                &{ space },
                &BasePage::space(marked_page),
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
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        ConcurrentSweeperTest::StartSweeping(this as *mut ConcurrentSweeperTest);
        // Wait for concurrent sweeping to finish.
        ConcurrentSweeperTest::WaitForConcurrentSweeping(this as *mut ConcurrentSweeperTest);
        let hoh = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(marked_object as *mut rt::c_void)
            as *const HeapObjectHeader;
        if HeapBase::generational_gc_supported(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
            &raw const (*this).base.base,
        )) as *const HeapBase)
        {
            // Check that the marked object is still marked.
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(hoh)),
                    expected_result: true,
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
                                __data_: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                                __size_: 62,
                                _of: std::marker::PhantomData,
                            },
                            215,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"hoh.IsMarked()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        } else {
            // Check that the marked object was unmarked.
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(hoh)),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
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
                                __data_: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                                __size_: 62,
                                _of: std::marker::PhantomData,
                            },
                            218,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"hoh.IsMarked()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
        }
        // The page should not have been removed on the background threads.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ConcurrentSweeperTest::PageInBackend(
                    this as *mut ConcurrentSweeperTest,
                    unmarked_page,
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
                            __data_: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        222,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PageInBackend(unmarked_page)".as_ptr(),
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
        ConcurrentSweeperTest::FinishSweeping(this as *mut ConcurrentSweeperTest);
        // Check that free list entries are created right away for non-finalizable
        // objects, but not immediately returned to the space's freelist.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ConcurrentSweeperTest::PageInBackend(
                    this as *mut ConcurrentSweeperTest,
                    unmarked_page,
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        228,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PageInBackend(unmarked_page)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        // Check that marked pages are returned to space right away.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_c566(
                &raw mut gtest_ar,
                c"space.end()".as_ptr(),
                c"std::find(space.begin(), space.end(), marked_page)".as_ptr(),
                &BaseSpace::end(space),
                &__Cr_find_T_T_T_232_a6d55::<BasePage>(
                    BaseSpace::begin(space),
                    BaseSpace::end(space),
                    &raw const marked_page,
                ),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
    }
}

pub static ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test_test_info_() {
    *ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f63e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConcurrentSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BackgroundSweepOfLargePage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ConcurrentSweeperTest(),
            SuiteApiResolver::<ConcurrentSweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<ConcurrentSweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                192,
            ),
            unique_ptr_f63e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test>>(
                    TestFactoryImpl::<ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test>::internal_new_66373(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentSweeperTest_BackgroundSweepOfLargePage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConcurrentSweeperTest::dtor(this as *mut ConcurrentSweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test {
    pub base: ConcurrentSweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test),
    pub delete: unsafe fn(*mut ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test),
    pub SetUp: unsafe fn(*mut ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test),
    pub TearDown: unsafe fn(*mut ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test),
    pub TestBody: unsafe fn(*mut ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test_vtable {
        destroy: ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentSweeperTest::ctor(this as *mut ConcurrentSweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Finalizable types are left intact by concurrent sweeper.
        rt::local!(pages, set_BasePage_ptr);
        set_BasePage_ptr::ctor(pages);
        let _pages = rt::guard(pages);
        let mut objects = vector_void_ptr::new();
        let _objects = rt::guard(&raw mut objects);
        let mut space: *mut BaseSpace = std::ptr::null_mut::<BaseSpace>();
        for _ in 0..ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test_TestBody_kNumberOfObjects {
            let object =
                MakeGarbageCollected_NormalFinalizable(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
            vector_void_ptr::__Cr_push_back_T_780bf(&raw mut objects, object as *mut rt::c_void);
            let page = BasePage::internal_FromPayload_void_ptr_18f29(object as *mut rt::c_void);
            set_BasePage_ptr::__Cr_insert_T_986d1(pages, &raw const page);
            if space.is_null() {
                space = BasePage::space(page);
            }
        }
        ConcurrentSweeperTest::StartSweeping(this as *mut ConcurrentSweeperTest);
        // Wait for concurrent sweeping to finish.
        ConcurrentSweeperTest::WaitForConcurrentSweeping(this as *mut ConcurrentSweeperTest);
        // Check that pages are not returned right away.
        let mut begin_1 =
            set_BasePage_ptr::__Cr_begin_23251::<__Cr___tree_node_c55ed<*mut BasePage, *mut BasePage>>(pages);
        let end_1 = set_BasePage_ptr::__Cr_end_f4c17::<__Cr___tree_node_c55ed<*mut BasePage, *mut BasePage>>(pages);
        while __Cr_op_ne_T_T_76893::<*mut BasePage, __Cr___tree_node_c55ed<*mut BasePage, *mut BasePage>>(
            begin_1, end_1,
        ) {
            let page = *__tree_const_iterator_BasePage_ptr_d6b5::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_bea55::<*mut BasePage>(
                    &raw mut gtest_ar,
                    c"space->end()".as_ptr(),
                    c"std::find(space->begin(), space->end(), page)".as_ptr(),
                    &BaseSpace::end(space),
                    &__Cr_find_T_T_T_232_a6d55::<BasePage>(
                        BaseSpace::begin(space),
                        BaseSpace::end(space),
                        &raw const page,
                    ),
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
                            c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            258,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            __tree_const_iterator_BasePage_ptr_d6b5::op_inc(&raw mut begin_1);
        }
        // Check that finalizable objects are left intact in pages.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ConcurrentSweeperTest::FreeListContains(
                    this as *mut ConcurrentSweeperTest,
                    space,
                    &raw const objects,
                )),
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
                            __data_: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        261,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FreeListContains(*space, objects)".as_ptr(),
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
        // No finalizers have been executed.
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
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        ConcurrentSweeperTest::FinishSweeping(this as *mut ConcurrentSweeperTest);
        // Check that finalizable objects are swept and turned into freelist entries.
        ConcurrentSweeperTest::CheckFreeListEntries(this as *mut ConcurrentSweeperTest, &raw const objects);
        // Check that space's freelist contains these entries.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ConcurrentSweeperTest::FreeListContains(
                    this as *mut ConcurrentSweeperTest,
                    space,
                    &raw const objects,
                )),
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
                            __data_: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        270,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FreeListContains(*space, objects)".as_ptr(),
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
        // Check that finalizers have been executed.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kNumberOfObjects".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test_TestBody_kNumberOfObjects_.p(),
                g_destructor_callcount.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        272,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
    }
}

pub static ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test_test_info_() {
    *ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2038);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConcurrentSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeferredFinalizationOfNormalPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ConcurrentSweeperTest(),
            SuiteApiResolver::<ConcurrentSweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver::<ConcurrentSweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_2038::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test>,
                >(TestFactoryImpl::<
                    ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test,
                >::internal_new_cc694());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConcurrentSweeperTest::dtor(this as *mut ConcurrentSweeperTest); }
}

pub const ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test_TestBody_kNumberOfObjects: usize = 10;

pub static ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test_TestBody_kNumberOfObjects_: rt::Const<usize> =
    rt::Const::new(ConcurrentSweeperTest_DeferredFinalizationOfNormalPage_Test_TestBody_kNumberOfObjects);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test {
    pub base: ConcurrentSweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test),
    pub delete: unsafe fn(*mut ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test),
    pub SetUp: unsafe fn(*mut ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test),
    pub TearDown: unsafe fn(*mut ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test),
    pub TestBody: unsafe fn(*mut ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test_vtable {
        destroy: ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentSweeperTest::ctor(this as *mut ConcurrentSweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object =
            MakeGarbageCollected_LargeFinalizable(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        let page = BasePage::internal_FromPayload_void_ptr_18f29(object as *mut rt::c_void);
        let space = BasePage::space(page);
        ConcurrentSweeperTest::StartSweeping(this as *mut ConcurrentSweeperTest);
        // Wait for concurrent sweeping to finish.
        ConcurrentSweeperTest::WaitForConcurrentSweeping(this as *mut ConcurrentSweeperTest);
        // Check that the page is not returned to the space.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_bea55::<*mut BasePage>(
                &raw mut gtest_ar,
                c"space.end()".as_ptr(),
                c"std::find(space.begin(), space.end(), page)".as_ptr(),
                &BaseSpace::end(space),
                &__Cr_find_T_T_T_232_a6d55::<BasePage>(BaseSpace::begin(space), BaseSpace::end(space), &raw const page),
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
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        289,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Check that no destructors have been executed yet.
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
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        291,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        ConcurrentSweeperTest::FinishSweeping(this as *mut ConcurrentSweeperTest);
        // Check that the destructor was executed.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &1,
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
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        296,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        // Check that page was unmapped.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ConcurrentSweeperTest::PageInBackend(
                    this as *mut ConcurrentSweeperTest,
                    page,
                )),
                expected_result: false,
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
                            __data_: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        298,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PageInBackend(page)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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

pub static ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test_test_info_() {
    *ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_cb84_7cb84);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConcurrentSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeferredFinalizationOfLargePage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ConcurrentSweeperTest(),
            SuiteApiResolver::<ConcurrentSweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                275,
            ),
            SuiteApiResolver::<ConcurrentSweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                275,
            ),
            __Cr_unique_ptr_cb84_7cb84::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test>,
                >(TestFactoryImpl::<
                    ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test,
                >::internal_new_7f61c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentSweeperTest_DeferredFinalizationOfLargePage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConcurrentSweeperTest::dtor(this as *mut ConcurrentSweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test {
    pub base: ConcurrentSweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test),
    pub delete: unsafe fn(*mut ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test),
    pub SetUp: unsafe fn(*mut ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test),
    pub TearDown: unsafe fn(*mut ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test),
    pub TestBody: unsafe fn(*mut ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test_vtable {
        destroy: ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentSweeperTest::ctor(this as *mut ConcurrentSweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This test fails with TSAN when large pages are destroyed concurrently
        // without proper support by the backend.
        let object =
            MakeGarbageCollected_LargeNonFinalizable(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        let page = BasePage::internal_FromPayload_void_ptr_18f29(object as *mut rt::c_void);
        ConcurrentSweeperTest::StartSweeping(this as *mut ConcurrentSweeperTest);
        // Allocating another large object should not race here.
        MakeGarbageCollected_LargeNonFinalizable(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        // Wait for concurrent sweeping to finish.
        ConcurrentSweeperTest::WaitForConcurrentSweeping(this as *mut ConcurrentSweeperTest);
        ConcurrentSweeperTest::FinishSweeping(this as *mut ConcurrentSweeperTest);
        // Check that page was unmapped.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ConcurrentSweeperTest::PageInBackend(
                    this as *mut ConcurrentSweeperTest,
                    page,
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
                            __data_: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        320,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PageInBackend(page)".as_ptr(),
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

pub static ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test_test_info_() {
    *ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f482);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConcurrentSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DestroyLargePageOnMainThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ConcurrentSweeperTest(),
            SuiteApiResolver::<ConcurrentSweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                301,
            ),
            SuiteApiResolver::<ConcurrentSweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                301,
            ),
            unique_ptr_f482::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test>>(
                    TestFactoryImpl::<ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test>::internal_new_b7ef3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentSweeperTest_DestroyLargePageOnMainThread_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConcurrentSweeperTest::dtor(this as *mut ConcurrentSweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTest_IncrementalSweeping_Test {
    pub base: ConcurrentSweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTest_IncrementalSweeping_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentSweeperTest_IncrementalSweeping_Test),
    pub delete: unsafe fn(*mut ConcurrentSweeperTest_IncrementalSweeping_Test),
    pub SetUp: unsafe fn(*mut ConcurrentSweeperTest_IncrementalSweeping_Test),
    pub TearDown: unsafe fn(*mut ConcurrentSweeperTest_IncrementalSweeping_Test),
    pub TestBody: unsafe fn(*mut ConcurrentSweeperTest_IncrementalSweeping_Test),
    pub Setup:
        unsafe fn(*mut ConcurrentSweeperTest_IncrementalSweeping_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentSweeperTest_IncrementalSweeping_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentSweeperTest_IncrementalSweeping_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentSweeperTest_IncrementalSweeping_Test_vtable {
        destroy: ConcurrentSweeperTest_IncrementalSweeping_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentSweeperTest_IncrementalSweeping_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentSweeperTest_IncrementalSweeping_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentSweeperTest_IncrementalSweeping_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentSweeperTest::ctor(this as *mut ConcurrentSweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentSweeperTest_IncrementalSweeping_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(disable_concurrent_sweeper, TestPlatform_DisableBackgroundTasksScope);
        TestPlatform_DisableBackgroundTasksScope::ctor(
            disable_concurrent_sweeper,
            TestWithPlatform::GetPlatform(&raw const (*this).base.base.base),
        );
        let _disable_concurrent_sweeper = rt::guard(disable_concurrent_sweeper);
        let this_1 = TestWithPlatform::GetPlatform(&raw const (*this).base.base.base) as *mut DefaultPlatform;
        let _task_runner = rt::scoped(DefaultPlatform::GetForegroundTaskRunner(this_1, task_priority::kUserBlocking));
        // Create two unmarked objects.
        MakeGarbageCollected_NormalFinalizable(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        MakeGarbageCollected_LargeFinalizable(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        // Create two marked objects.
        let marked_normal_object =
            MakeGarbageCollected_NormalFinalizable(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        let marked_large_object =
            MakeGarbageCollected_LargeFinalizable(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        let marked_normal_header =
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(marked_normal_object as *mut rt::c_void);
        let marked_large_header =
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(marked_large_object as *mut rt::c_void);
        ConcurrentSweeperTest::MarkObject(this as *mut ConcurrentSweeperTest, marked_normal_object as *mut rt::c_void);
        ConcurrentSweeperTest::MarkObject(this as *mut ConcurrentSweeperTest, marked_large_object as *mut rt::c_void);
        ConcurrentSweeperTest::StartSweeping(this as *mut ConcurrentSweeperTest);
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
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        349,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(marked_normal_header)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        350,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marked_normal_header.IsMarked()".as_ptr(),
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
        // Live large objects are eagerly swept.
        if HeapBase::generational_gc_supported(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
            &raw const (*this).base.base,
        )) as *const HeapBase)
        {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(marked_large_header)),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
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
                                __data_: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                                __size_: 62,
                                _of: std::marker::PhantomData,
                            },
                            353,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_12.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"marked_large_header.IsMarked()".as_ptr(),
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
        } else {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(marked_large_header)),
                    expected_result: false,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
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
                                __data_: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                                __size_: 62,
                                _of: std::marker::PhantomData,
                            },
                            355,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_16.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"marked_large_header.IsMarked()".as_ptr(),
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
        // Wait for incremental sweeper to finish.
        TestPlatform::RunAllForegroundTasks(TestWithPlatform::GetPlatform(&raw const (*this).base.base.base));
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
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        if HeapBase::generational_gc_supported(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
            &raw const (*this).base.base,
        )) as *const HeapBase)
        {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(marked_normal_header)),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_20, Message);
                        rt::temp!(t_23, basic_string<i8>);
                        rt::temp!(t_22, AssertHelper);
                        Message::ctor(t_20.p());
                        let a_21 = t_20.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_22.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                                __size_: 62,
                                _of: std::marker::PhantomData,
                            },
                            364,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_23.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"marked_normal_header.IsMarked()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_23.live()
                            }),
                        );
                        AssertHelper::op_assign(t_22.live(), a_21);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(marked_large_header)),
                    expected_result: true,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_24, Message);
                        rt::temp!(t_27, basic_string<i8>);
                        rt::temp!(t_26, AssertHelper);
                        Message::ctor(t_24.p());
                        let a_25 = t_24.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_26.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                                __size_: 62,
                                _of: std::marker::PhantomData,
                            },
                            365,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_27.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"marked_large_header.IsMarked()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_27.live()
                            }),
                        );
                        AssertHelper::op_assign(t_26.live(), a_25);
                    }
                }
            }
        } else {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(marked_normal_header)),
                    expected_result: false,
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_28, Message);
                        rt::temp!(t_31, basic_string<i8>);
                        rt::temp!(t_30, AssertHelper);
                        Message::ctor(t_28.p());
                        let a_29 = t_28.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_30.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                                __size_: 62,
                                _of: std::marker::PhantomData,
                            },
                            367,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_31.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"marked_normal_header.IsMarked()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_31.live()
                            }),
                        );
                        AssertHelper::op_assign(t_30.live(), a_29);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(marked_large_header)),
                    expected_result: false,
                };
                let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_32, Message);
                        rt::temp!(t_35, basic_string<i8>);
                        rt::temp!(t_34, AssertHelper);
                        Message::ctor(t_32.p());
                        let a_33 = t_32.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_34.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                                __size_: 62,
                                _of: std::marker::PhantomData,
                            },
                            368,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_35.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"marked_large_header.IsMarked()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_35.live()
                            }),
                        );
                        AssertHelper::op_assign(t_34.live(), a_33);
                    }
                }
            }
        }
        ConcurrentSweeperTest::FinishSweeping(this as *mut ConcurrentSweeperTest);
    }
}

pub static ConcurrentSweeperTest_IncrementalSweeping_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConcurrentSweeperTest_IncrementalSweeping_Test_test_info_() {
    *ConcurrentSweeperTest_IncrementalSweeping_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_417d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConcurrentSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IncrementalSweeping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ConcurrentSweeperTest(),
            SuiteApiResolver::<ConcurrentSweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                323,
            ),
            SuiteApiResolver::<ConcurrentSweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                323,
            ),
            unique_ptr_417d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConcurrentSweeperTest_IncrementalSweeping_Test>>(
                    TestFactoryImpl::<ConcurrentSweeperTest_IncrementalSweeping_Test>::internal_new_f22b2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentSweeperTest_IncrementalSweeping_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConcurrentSweeperTest::dtor(this as *mut ConcurrentSweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test {
    pub base: ConcurrentSweeperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test),
    pub delete: unsafe fn(*mut ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test),
    pub SetUp: unsafe fn(*mut ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test),
    pub TearDown: unsafe fn(*mut ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test),
    pub TestBody: unsafe fn(*mut ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test_vtable {
        destroy: ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentSweeperTest::ctor(this as *mut ConcurrentSweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        // First, allocate the full page of finalizable objects.
        let objects_to_allocated: usize = 2302;
        let first_obj =
            MakeGarbageCollected_NormalFinalizable(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        let finalizable_page = BasePage::internal_FromInnerAddress_HeapBase_ptr_void_ptr_5a1ea(
            HeapBase::internal_From_HeapHandle_ref_39c7f(TestWithHeap::GetHeapHandle(&raw const (*this).base.base)),
            first_obj as *mut rt::c_void,
        );
        for _ in 1..objects_to_allocated {
            MakeGarbageCollected_NormalFinalizable(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        }
        // Then, allocate a new unfinalizable object on a fresh page. We do that so
        // that the sweeper on allocation doesn't allocate a new page.
        let non_finalizable =
            MakeGarbageCollected_NormalNonFinalizable(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        let non_finalizable_page = BasePage::internal_FromInnerAddress_HeapBase_ptr_void_ptr_5a1ea(
            HeapBase::internal_From_HeapHandle_ref_39c7f(TestWithHeap::GetHeapHandle(&raw const (*this).base.base)),
            non_finalizable as *mut rt::c_void,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_e55d7::<BasePage>(
                &raw mut gtest_ar,
                c"finalizable_page".as_ptr(),
                c"non_finalizable_page".as_ptr(),
                &raw const finalizable_page,
                &raw const non_finalizable_page,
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
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        395,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        // Start the GC without sweeping.
        Heap::CollectGarbage(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)),
            ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test_TestBody_config,
        );
        ConcurrentSweeperTest::WaitForConcurrentSweeping(this as *mut ConcurrentSweeperTest);
        // Allocate and sweep.
        let allocated_after_sweeping =
            MakeGarbageCollected_NormalFinalizable(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        // Check that the empty page of finalizable objects was returned.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasePage>(
                &raw mut gtest_ar,
                c"finalizable_page".as_ptr(),
                c"NormalPage::FromInnerAddress(&HeapBase::From(GetHeapHandle()), allocated_after_sweeping)".as_ptr(),
                &raw const finalizable_page,
                &BasePage::internal_FromInnerAddress_HeapBase_ptr_void_ptr_5a1ea(
                    HeapBase::internal_From_HeapHandle_ref_39c7f(TestWithHeap::GetHeapHandle(
                        &raw const (*this).base.base,
                    )),
                    allocated_after_sweeping as *mut rt::c_void,
                ),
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
                        c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                        412,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test_test_info_() {
    *ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4245);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConcurrentSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SweepOnAllocationReturnEmptyPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ConcurrentSweeperTest(),
            SuiteApiResolver::<ConcurrentSweeperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                374,
            ),
            SuiteApiResolver::<ConcurrentSweeperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/concurrent-sweeper-unittest.cc".as_ptr(),
                374,
            ),
            unique_ptr_4245::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test>,
                >(TestFactoryImpl::<
                    ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test,
                >::internal_new_28074());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConcurrentSweeperTest::dtor(this as *mut ConcurrentSweeperTest); }
}

/// Start the GC without sweeping.
pub const ConcurrentSweeperTest_SweepOnAllocationReturnEmptyPage_Test_TestBody_config: GCConfig = GCConfig {
    collection_type: collection_type::kMajor,
    stack_state: embedder_stack_state::kNoHeapPointers,
    marking_type: heap_marking_type::kAtomic,
    sweeping_type: heap_sweeping_type::kIncrementalAndConcurrent,
    free_memory_handling: free_memory_handling::kRetainMemory,
    is_forced_gc: marking_config_is_forced_gc::kNotForced,
};
