// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/weak-container-unittest.cc

use crate::include::cppgc::common::{EmbedderStackState, embedder_stack_state};
use crate::include::cppgc::heap::{heap_marking_type, heap_sweeping_type};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitBase};
use crate::include::cppgc::visitor::Visitor;
use crate::lib::__atomic::atomic::__Cr___atomic_base_b8bb1;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_04f0_f04f0, __Cr_unique_ptr_34b5_a34b5, __Cr_unique_ptr_4cfd_d4cfd, make_unique_T_712,
    unique_ptr_114e, unique_ptr_5b88, unique_ptr_5d4c, unique_ptr_9a8e, unique_ptr_Marker, unique_ptr_MarkerBase,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{CmpEQImpl_usize, V8_Fatal};
use crate::src::copies::base::macros::RoundUp_8_usize;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_Marker_0;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{MarkingConfig, collection_type, marking_config_is_forced_gc};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marker::{Marker, MarkerBase};
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_NonTraceableGCed, MakeGarbageCollected_TraceableGCed,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperNE_u32_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WeakContainerTest;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::test_::unittests::heap::cppgc::tests::{TestWithHeap, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTest {
    pub base: TestWithHeap,
    pub marked_bytes_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTest_vtable {
    pub destroy: unsafe fn(*mut WeakContainerTest),
    pub delete: unsafe fn(*mut WeakContainerTest),
    pub SetUp: unsafe fn(*mut WeakContainerTest),
    pub TearDown: unsafe fn(*mut WeakContainerTest),
    pub TestBody: unsafe fn(*mut WeakContainerTest),
    pub Setup: unsafe fn(*mut WeakContainerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakContainerTest_VTABLE: rt::Const<(rt::VTable<WeakContainerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakContainerTest_vtable {
            destroy: WeakContainerTest::dtor,
            delete: |p0| unsafe {
                WeakContainerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WeakContainerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const WeakContainerTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).marked_bytes_ = 0;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }

    #[inline]
    pub unsafe fn StartMarking(this: *mut Self) {
        let _cmp = CmpEQImpl_usize(
            0,
            StatsCollector::marked_bytes(HeapBase::stats_collector(Heap::AsBase(Heap::internal_From_Heap_ptr_ec67b(
                TestWithHeap::GetHeap(this as *const TestWithHeap),
            )))),
        );
        rt::check!(_cmp, V8_Fatal, c"0u == Heap::From(GetHeap())->AsBase().stats_collector()->marked_bytes()");
        let config = MarkingConfig {
            collection_type: collection_type::kMajor,
            stack_state: embedder_stack_state::kNoHeapPointers,
            marking_type: heap_marking_type::kIncremental,
            is_forced_gc: marking_config_is_forced_gc::kNotForced,
        };
        {
            rt::temp!(t_4, shared_ptr<TestPlatform>);
            rt::temp!(t_5, unique_ptr_Marker);
            let p_1 =
                Heap::AsBase(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap)));
            *t_4.p() = TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base);
            *t_5.p() = make_unique_Marker_0(p_1, &raw mut (*(*t_4.live()).get()).base.base, config);
            let a_3 = t_5.live();
            unique_ptr_MarkerBase::__Cr_op_assign_T_213_8bd7d::<Marker>(
                TestWithHeap::GetMarkerRef(this as *mut TestWithHeap),
                a_3,
            );
        }
        MarkerBase::StartMarking((*TestWithHeap::GetMarkerRef(this as *mut TestWithHeap)).op_arrow());
    }

    #[inline]
    pub unsafe fn FinishMarking(this: *mut Self, stack_state: EmbedderStackState) {
        MarkerBase::FinishMarking((*TestWithHeap::GetMarkerRef(this as *mut TestWithHeap)).op_arrow(), stack_state);
        (*this).marked_bytes_ = StatsCollector::marked_bytes(HeapBase::stats_collector(Heap::AsBase(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap)),
        )));
        unique_ptr_MarkerBase::reset_MarkerBase_ptr(
            TestWithHeap::GetMarkerRef(this as *mut TestWithHeap),
            std::ptr::null_mut::<MarkerBase>(),
        );
        StatsCollector::NotifySweepingCompleted(
            HeapBase::stats_collector(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                this as *const TestWithHeap,
            )) as *mut HeapBase),
            heap_sweeping_type::kAtomic,
        );
    }

    #[inline]
    pub unsafe fn GetMarkedBytes(this: *const Self) -> usize { (*this).marked_bytes_ }
}

#[inline]
pub unsafe fn SizeOf<T: Copy>() -> usize { RoundUp_8_usize(size_of::<T>() + size_of::<HeapObjectHeader>()) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceableGCed {
    pub n_trace_calls: usize,
}

impl TraceableGCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { n_trace_calls: 0 } }

    #[inline]
    pub unsafe fn Trace(this: *const Self, p1: *mut Visitor) {
        __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*(this as *mut Self)).n_trace_calls as *mut __Cr___atomic_base_b8bb1<usize>,
            1,
            memory_order_relaxed,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonTraceableGCed {
    pub n_trace_calls: usize,
}

impl NonTraceableGCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { n_trace_calls: 0 } }

    #[inline]
    pub unsafe fn Trace(this: *const Self, p1: *mut Visitor) {
        (*(this as *mut Self)).n_trace_calls = (*(this as *mut Self)).n_trace_calls.wrapping_add(1);
    }
}

pub unsafe fn EmptyWeakCallback_plain(p0: *const LivenessBroker, p1: *const rt::c_void) { EmptyWeakCallback(*p0, p1) }

pub unsafe fn EmptyWeakCallback(p1: LivenessBroker, p2: *const rt::c_void) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTrait_TraceableGCed {
    pub _empty: u8,
}

impl TraceTrait_TraceableGCed {
    #[inline]
    pub unsafe fn GetWeakTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<TraceableGCed>::internal_Trace_Visitor_ptr_void_ptr_c8ecc),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTrait_NonTraceableGCed {
    pub _empty: u8,
}

impl TraceTrait_NonTraceableGCed {
    #[inline]
    pub unsafe fn GetWeakTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: None }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTest_TraceableGCedTraced_Test {
    pub base: WeakContainerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTest_TraceableGCedTraced_Test_vtable {
    pub destroy: unsafe fn(*mut WeakContainerTest_TraceableGCedTraced_Test),
    pub delete: unsafe fn(*mut WeakContainerTest_TraceableGCedTraced_Test),
    pub SetUp: unsafe fn(*mut WeakContainerTest_TraceableGCedTraced_Test),
    pub TearDown: unsafe fn(*mut WeakContainerTest_TraceableGCedTraced_Test),
    pub TestBody: unsafe fn(*mut WeakContainerTest_TraceableGCedTraced_Test),
    pub Setup: unsafe fn(*mut WeakContainerTest_TraceableGCedTraced_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakContainerTest_TraceableGCedTraced_Test_VTABLE: rt::Const<(
    rt::VTable<WeakContainerTest_TraceableGCedTraced_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakContainerTest_TraceableGCedTraced_Test_vtable {
        destroy: WeakContainerTest_TraceableGCedTraced_Test::dtor,
        delete: |p0| unsafe {
            WeakContainerTest_TraceableGCedTraced_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakContainerTest_TraceableGCedTraced_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakContainerTest_TraceableGCedTraced_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let obj = MakeGarbageCollected_TraceableGCed(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        (*obj).n_trace_calls = 0;
        WeakContainerTest::StartMarking(this as *mut WeakContainerTest);
        Visitor::TraceWeakContainer_TraceableGCed(
            MarkerBase::Visitor((*TestWithHeap::GetMarkerRef(&raw mut (*this).base.base)).op_arrow()),
            obj,
            Some(EmptyWeakCallback_plain),
            std::ptr::null::<rt::c_void>(),
        );
        WeakContainerTest::FinishMarking(this as *mut WeakContainerTest, embedder_stack_state::kNoHeapPointers);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"obj->n_trace_calls".as_ptr(),
                &0,
                &raw const (*obj).n_trace_calls,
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"SizeOf<TraceableGCed>()".as_ptr(),
                c"GetMarkedBytes()".as_ptr(),
                &SizeOf::<TraceableGCed>(),
                &WeakContainerTest::GetMarkedBytes(this as *const WeakContainerTest),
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WeakContainerTest::ctor(this as *mut WeakContainerTest);
        *(this as *mut *const rt::Table) =
            &raw const WeakContainerTest_TraceableGCedTraced_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakContainerTest_TraceableGCedTraced_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakContainerTest_TraceableGCedTraced_Test_test_info_() {
    *WeakContainerTest_TraceableGCedTraced_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4cfd_d4cfd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WeakContainerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TraceableGCedTraced".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    90,
                );
                t_2.live()
            },
            GetTypeId_WeakContainerTest(),
            SuiteApiResolver::<WeakContainerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                90,
            ),
            SuiteApiResolver::<WeakContainerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                90,
            ),
            __Cr_unique_ptr_4cfd_d4cfd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WeakContainerTest_TraceableGCedTraced_Test>>(
                    TestFactoryImpl::<WeakContainerTest_TraceableGCedTraced_Test>::internal_new_b8109(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakContainerTest_TraceableGCedTraced_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WeakContainerTest::dtor(this as *mut WeakContainerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTest_NonTraceableGCedNotTraced_Test {
    pub base: WeakContainerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTest_NonTraceableGCedNotTraced_Test_vtable {
    pub destroy: unsafe fn(*mut WeakContainerTest_NonTraceableGCedNotTraced_Test),
    pub delete: unsafe fn(*mut WeakContainerTest_NonTraceableGCedNotTraced_Test),
    pub SetUp: unsafe fn(*mut WeakContainerTest_NonTraceableGCedNotTraced_Test),
    pub TearDown: unsafe fn(*mut WeakContainerTest_NonTraceableGCedNotTraced_Test),
    pub TestBody: unsafe fn(*mut WeakContainerTest_NonTraceableGCedNotTraced_Test),
    pub Setup:
        unsafe fn(*mut WeakContainerTest_NonTraceableGCedNotTraced_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakContainerTest_NonTraceableGCedNotTraced_Test_VTABLE: rt::Const<(
    rt::VTable<WeakContainerTest_NonTraceableGCedNotTraced_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakContainerTest_NonTraceableGCedNotTraced_Test_vtable {
        destroy: WeakContainerTest_NonTraceableGCedNotTraced_Test::dtor,
        delete: |p0| unsafe {
            WeakContainerTest_NonTraceableGCedNotTraced_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakContainerTest_NonTraceableGCedNotTraced_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakContainerTest_NonTraceableGCedNotTraced_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let obj =
            MakeGarbageCollected_NonTraceableGCed(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        (*obj).n_trace_calls = 0;
        WeakContainerTest::StartMarking(this as *mut WeakContainerTest);
        Visitor::TraceWeakContainer_NonTraceableGCed(
            MarkerBase::Visitor((*TestWithHeap::GetMarkerRef(&raw mut (*this).base.base)).op_arrow()),
            obj,
            Some(EmptyWeakCallback_plain),
            std::ptr::null::<rt::c_void>(),
        );
        WeakContainerTest::FinishMarking(this as *mut WeakContainerTest, embedder_stack_state::kNoHeapPointers);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"obj->n_trace_calls".as_ptr(),
                &0,
                &raw const (*obj).n_trace_calls,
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"SizeOf<NonTraceableGCed>()".as_ptr(),
                c"GetMarkedBytes()".as_ptr(),
                &SizeOf::<NonTraceableGCed>(),
                &WeakContainerTest::GetMarkedBytes(this as *const WeakContainerTest),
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WeakContainerTest::ctor(this as *mut WeakContainerTest);
        *(this as *mut *const rt::Table) =
            &raw const WeakContainerTest_NonTraceableGCedNotTraced_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakContainerTest_NonTraceableGCedNotTraced_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakContainerTest_NonTraceableGCedNotTraced_Test_test_info_() {
    *WeakContainerTest_NonTraceableGCedNotTraced_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5d4c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WeakContainerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NonTraceableGCedNotTraced".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            GetTypeId_WeakContainerTest(),
            SuiteApiResolver::<WeakContainerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<WeakContainerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                101,
            ),
            unique_ptr_5d4c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WeakContainerTest_NonTraceableGCedNotTraced_Test>>(
                    TestFactoryImpl::<WeakContainerTest_NonTraceableGCedNotTraced_Test>::internal_new_dcf06(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakContainerTest_NonTraceableGCedNotTraced_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WeakContainerTest::dtor(this as *mut WeakContainerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test {
    pub base: WeakContainerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test_vtable {
    pub destroy: unsafe fn(*mut WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test),
    pub delete: unsafe fn(*mut WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test),
    pub SetUp: unsafe fn(*mut WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test),
    pub TearDown: unsafe fn(*mut WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test),
    pub TestBody: unsafe fn(*mut WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test),
    pub Setup: unsafe fn(
        *mut WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test_VTABLE: rt::Const<(
    rt::VTable<WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test_vtable {
        destroy: WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test::dtor,
        delete: |p0| unsafe {
            WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let obj =
            MakeGarbageCollected_NonTraceableGCed(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        (*obj).n_trace_calls = 0;
        WeakContainerTest::StartMarking(this as *mut WeakContainerTest);
        Visitor::TraceWeakContainer_NonTraceableGCed(
            MarkerBase::Visitor((*TestWithHeap::GetMarkerRef(&raw mut (*this).base.base)).op_arrow()),
            obj,
            Some(EmptyWeakCallback_plain),
            std::ptr::null::<rt::c_void>(),
        );
        WeakContainerTest::FinishMarking(this as *mut WeakContainerTest, embedder_stack_state::kMayContainHeapPointers);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"obj->n_trace_calls".as_ptr(),
                &0,
                &raw const (*obj).n_trace_calls,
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"SizeOf<NonTraceableGCed>()".as_ptr(),
                c"GetMarkedBytes()".as_ptr(),
                &SizeOf::<NonTraceableGCed>(),
                &WeakContainerTest::GetMarkedBytes(this as *const WeakContainerTest),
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WeakContainerTest::ctor(this as *mut WeakContainerTest);
        *(this as *mut *const rt::Table) =
            &raw const WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test_test_info_() {
    *WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9a8e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WeakContainerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NonTraceableGCedNotTracedConservatively".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    112,
                );
                t_2.live()
            },
            GetTypeId_WeakContainerTest(),
            SuiteApiResolver::<WeakContainerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolver::<WeakContainerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                112,
            ),
            unique_ptr_9a8e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test>,
                >(TestFactoryImpl::<
                    WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test,
                >::internal_new_b3c41());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakContainerTest_NonTraceableGCedNotTracedConservatively_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WeakContainerTest::dtor(this as *mut WeakContainerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test {
    pub base: WeakContainerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test_vtable {
    pub destroy: unsafe fn(*mut WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test),
    pub delete: unsafe fn(*mut WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test),
    pub SetUp: unsafe fn(*mut WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test),
    pub TearDown: unsafe fn(*mut WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test),
    pub TestBody: unsafe fn(*mut WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test),
    pub Setup: unsafe fn(
        *mut WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test_VTABLE: rt::Const<(
    rt::VTable<WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test_vtable {
        destroy: WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test::dtor,
        delete: |p0| unsafe {
            WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let obj = MakeGarbageCollected_TraceableGCed(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        (*obj).n_trace_calls = 0;
        WeakContainerTest::StartMarking(this as *mut WeakContainerTest);
        Visitor::TraceWeakContainer_TraceableGCed(
            MarkerBase::Visitor((*TestWithHeap::GetMarkerRef(&raw mut (*this).base.base)).op_arrow()),
            obj,
            Some(EmptyWeakCallback_plain),
            std::ptr::null::<rt::c_void>(),
        );
        WeakContainerTest::FinishMarking(this as *mut WeakContainerTest, embedder_stack_state::kNoHeapPointers);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"obj->n_trace_calls".as_ptr(),
                &1,
                &raw const (*obj).n_trace_calls,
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"SizeOf<TraceableGCed>()".as_ptr(),
                c"GetMarkedBytes()".as_ptr(),
                &SizeOf::<TraceableGCed>(),
                &WeakContainerTest::GetMarkedBytes(this as *const WeakContainerTest),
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WeakContainerTest::ctor(this as *mut WeakContainerTest);
        *(this as *mut *const rt::Table) =
            &raw const WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test_test_info_() {
    *WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_114e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WeakContainerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PreciseGCTracesWeakContainerWhenTraced".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    123,
                );
                t_2.live()
            },
            GetTypeId_WeakContainerTest(),
            SuiteApiResolver::<WeakContainerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                123,
            ),
            SuiteApiResolver::<WeakContainerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                123,
            ),
            unique_ptr_114e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test>,
                >(TestFactoryImpl::<
                    WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test,
                >::internal_new_5e3ba());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakContainerTest_PreciseGCTracesWeakContainerWhenTraced_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WeakContainerTest::dtor(this as *mut WeakContainerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTest_ConservativeGCTracesWeakContainer_Test {
    pub base: WeakContainerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTest_ConservativeGCTracesWeakContainer_Test_vtable {
    pub destroy: unsafe fn(*mut WeakContainerTest_ConservativeGCTracesWeakContainer_Test),
    pub delete: unsafe fn(*mut WeakContainerTest_ConservativeGCTracesWeakContainer_Test),
    pub SetUp: unsafe fn(*mut WeakContainerTest_ConservativeGCTracesWeakContainer_Test),
    pub TearDown: unsafe fn(*mut WeakContainerTest_ConservativeGCTracesWeakContainer_Test),
    pub TestBody: unsafe fn(*mut WeakContainerTest_ConservativeGCTracesWeakContainer_Test),
    pub Setup: unsafe fn(
        *mut WeakContainerTest_ConservativeGCTracesWeakContainer_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakContainerTest_ConservativeGCTracesWeakContainer_Test_VTABLE: rt::Const<(
    rt::VTable<WeakContainerTest_ConservativeGCTracesWeakContainer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakContainerTest_ConservativeGCTracesWeakContainer_Test_vtable {
        destroy: WeakContainerTest_ConservativeGCTracesWeakContainer_Test::dtor,
        delete: |p0| unsafe {
            WeakContainerTest_ConservativeGCTracesWeakContainer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakContainerTest_ConservativeGCTracesWeakContainer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakContainerTest_ConservativeGCTracesWeakContainer_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let obj = MakeGarbageCollected_TraceableGCed(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        (*obj).n_trace_calls = 0;
        WeakContainerTest::StartMarking(this as *mut WeakContainerTest);
        Visitor::TraceWeakContainer_TraceableGCed(
            MarkerBase::Visitor((*TestWithHeap::GetMarkerRef(&raw mut (*this).base.base)).op_arrow()),
            obj,
            Some(EmptyWeakCallback_plain),
            std::ptr::null::<rt::c_void>(),
        );
        WeakContainerTest::FinishMarking(this as *mut WeakContainerTest, embedder_stack_state::kMayContainHeapPointers);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"obj->n_trace_calls".as_ptr(),
                &2,
                &raw const (*obj).n_trace_calls,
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"SizeOf<TraceableGCed>()".as_ptr(),
                c"GetMarkedBytes()".as_ptr(),
                &SizeOf::<TraceableGCed>(),
                &WeakContainerTest::GetMarkedBytes(this as *const WeakContainerTest),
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WeakContainerTest::ctor(this as *mut WeakContainerTest);
        *(this as *mut *const rt::Table) =
            &raw const WeakContainerTest_ConservativeGCTracesWeakContainer_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakContainerTest_ConservativeGCTracesWeakContainer_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WeakContainerTest_ConservativeGCTracesWeakContainer_Test_test_info_() {
    *WeakContainerTest_ConservativeGCTracesWeakContainer_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5b88);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WeakContainerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConservativeGCTracesWeakContainer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    134,
                );
                t_2.live()
            },
            GetTypeId_WeakContainerTest(),
            SuiteApiResolver::<WeakContainerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                134,
            ),
            SuiteApiResolver::<WeakContainerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                134,
            ),
            unique_ptr_5b88::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WeakContainerTest_ConservativeGCTracesWeakContainer_Test>>(
                    TestFactoryImpl::<WeakContainerTest_ConservativeGCTracesWeakContainer_Test>::internal_new_f206c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakContainerTest_ConservativeGCTracesWeakContainer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WeakContainerTest::dtor(this as *mut WeakContainerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test {
    pub base: WeakContainerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test_vtable {
    pub destroy: unsafe fn(*mut WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test),
    pub delete: unsafe fn(*mut WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test),
    pub SetUp: unsafe fn(*mut WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test),
    pub TearDown: unsafe fn(*mut WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test),
    pub TestBody: unsafe fn(*mut WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test),
    pub Setup: unsafe fn(
        *mut WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test_VTABLE: rt::Const<(
    rt::VTable<WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test_vtable {
        destroy: WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test::dtor,
        delete: |p0| unsafe {
            WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let obj =
            MakeGarbageCollected_NonTraceableGCed(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        (*obj).n_trace_calls = 0;
        WeakContainerTest::StartMarking(this as *mut WeakContainerTest);
        Visitor::TraceWeakContainer_NonTraceableGCed(
            MarkerBase::Visitor((*TestWithHeap::GetMarkerRef(&raw mut (*this).base.base)).op_arrow()),
            obj,
            Some(EmptyWeakCallback_plain),
            std::ptr::null::<rt::c_void>(),
        );
        WeakContainerTest::FinishMarking(this as *mut WeakContainerTest, embedder_stack_state::kMayContainHeapPointers);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"obj->n_trace_calls".as_ptr(),
                &1,
                &raw const (*obj).n_trace_calls,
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"SizeOf<NonTraceableGCed>()".as_ptr(),
                c"GetMarkedBytes()".as_ptr(),
                &SizeOf::<NonTraceableGCed>(),
                &WeakContainerTest::GetMarkedBytes(this as *const WeakContainerTest),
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        157,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WeakContainerTest::ctor(this as *mut WeakContainerTest);
        *(this as *mut *const rt::Table) =
            &raw const WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test_test_info_() {
    *WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_34b5_a34b5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WeakContainerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConservativeGCTracesWeakContainerOnce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    145,
                );
                t_2.live()
            },
            GetTypeId_WeakContainerTest(),
            SuiteApiResolver::<WeakContainerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                145,
            ),
            SuiteApiResolver::<WeakContainerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                145,
            ),
            __Cr_unique_ptr_34b5_a34b5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test>,
                >(TestFactoryImpl::<
                    WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test,
                >::internal_new_0fbcf());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakContainerTest_ConservativeGCTracesWeakContainerOnce_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WeakContainerTest::dtor(this as *mut WeakContainerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallback {
    pub _empty: u8,
}

impl WeakCallback {
    #[inline]
    pub unsafe fn callback(p1: LivenessBroker, data: *const rt::c_void) {
        *WeakCallback_n_callback_called.p() = (*WeakCallback_n_callback_called.p()).wrapping_add(1);
        *WeakCallback_obj.p() = data;
    }

    pub unsafe fn callback_plain(p0: *const LivenessBroker, p1: *const rt::c_void) { Self::callback(*p0, p1) }
}

pub static WeakCallback_n_callback_called: rt::Global<usize> = rt::Global::new(0);

pub static WeakCallback_obj: rt::Global<*const rt::c_void> = rt::Global::new(std::ptr::null::<rt::c_void>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTest_WeakContainerWeakCallbackCalled_Test {
    pub base: WeakContainerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakContainerTest_WeakContainerWeakCallbackCalled_Test_vtable {
    pub destroy: unsafe fn(*mut WeakContainerTest_WeakContainerWeakCallbackCalled_Test),
    pub delete: unsafe fn(*mut WeakContainerTest_WeakContainerWeakCallbackCalled_Test),
    pub SetUp: unsafe fn(*mut WeakContainerTest_WeakContainerWeakCallbackCalled_Test),
    pub TearDown: unsafe fn(*mut WeakContainerTest_WeakContainerWeakCallbackCalled_Test),
    pub TestBody: unsafe fn(*mut WeakContainerTest_WeakContainerWeakCallbackCalled_Test),
    pub Setup: unsafe fn(
        *mut WeakContainerTest_WeakContainerWeakCallbackCalled_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakContainerTest_WeakContainerWeakCallbackCalled_Test_VTABLE: rt::Const<(
    rt::VTable<WeakContainerTest_WeakContainerWeakCallbackCalled_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakContainerTest_WeakContainerWeakCallbackCalled_Test_vtable {
        destroy: WeakContainerTest_WeakContainerWeakCallbackCalled_Test::dtor,
        delete: |p0| unsafe {
            WeakContainerTest_WeakContainerWeakCallbackCalled_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakContainerTest_WeakContainerWeakCallbackCalled_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakContainerTest_WeakContainerWeakCallbackCalled_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let obj = MakeGarbageCollected_TraceableGCed(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        *WeakCallback_n_callback_called.p() = 0;
        *WeakCallback_obj.p() = std::ptr::null::<rt::c_void>();
        WeakContainerTest::StartMarking(this as *mut WeakContainerTest);
        Visitor::TraceWeakContainer_TraceableGCed(
            MarkerBase::Visitor((*TestWithHeap::GetMarkerRef(&raw mut (*this).base.base)).op_arrow()),
            obj,
            Some(WeakCallback::callback_plain),
            obj as *const rt::c_void,
        );
        WeakContainerTest::FinishMarking(this as *mut WeakContainerTest, embedder_stack_state::kMayContainHeapPointers);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"WeakCallback::n_callback_called".as_ptr(),
                &0,
                WeakCallback_n_callback_called.p(),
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"SizeOf<TraceableGCed>()".as_ptr(),
                c"GetMarkedBytes()".as_ptr(),
                &SizeOf::<TraceableGCed>(),
                &WeakContainerTest::GetMarkedBytes(this as *const WeakContainerTest),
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3f9ad::<TraceableGCed>(
                &raw mut gtest_ar,
                c"obj".as_ptr(),
                c"WeakCallback::obj".as_ptr(),
                &raw const obj,
                WeakCallback_obj.p(),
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
                        c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WeakContainerTest::ctor(this as *mut WeakContainerTest);
        *(this as *mut *const rt::Table) =
            &raw const WeakContainerTest_WeakContainerWeakCallbackCalled_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakContainerTest_WeakContainerWeakCallbackCalled_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WeakContainerTest_WeakContainerWeakCallbackCalled_Test_test_info_() {
    *WeakContainerTest_WeakContainerWeakCallbackCalled_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_04f0_f04f0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WeakContainerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakContainerWeakCallbackCalled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    175,
                );
                t_2.live()
            },
            GetTypeId_WeakContainerTest(),
            SuiteApiResolver::<WeakContainerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver::<WeakContainerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/weak-container-unittest.cc".as_ptr(),
                175,
            ),
            __Cr_unique_ptr_04f0_f04f0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WeakContainerTest_WeakContainerWeakCallbackCalled_Test>>(
                    TestFactoryImpl::<WeakContainerTest_WeakContainerWeakCallbackCalled_Test>::internal_new_7d440(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakContainerTest_WeakContainerWeakCallbackCalled_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WeakContainerTest::dtor(this as *mut WeakContainerTest); }
}
