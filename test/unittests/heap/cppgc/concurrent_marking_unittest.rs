// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/concurrent-marking-unittest.cc

use crate::imports::join;
use crate::include::cppgc::common::{EmbedderStackState, embedder_stack_state};
use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::heap_consistency::HeapConsistency;
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, StrongPersistentPolicy};
use crate::include::cppgc::internal::write_barrier::{WriteBarrier_Params, write_barrier_type};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{
    BasicMember, BasicMember_992f, BasicMember_GCedWithCallback_1b63, BasicMember_GCed_04ec, BasicMember_GCed_06c3,
    BasicMember_Mixin_4b7b, BasicMember_WeakTableBacking_69b1, BasicMember_cfe0,
};
use crate::include::cppgc::persistent::{
    BasicPersistent, BasicPersistent_1e16, BasicPersistent_7b03, BasicPersistent_9da4,
    BasicPersistent_GCedHolder_GCed_7fe2, BasicPersistent_GCedHolder_Mixin_1b77,
};
use crate::include::cppgc::testing::StandaloneTestingHeap;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::{Visitor, Visitor_vtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_4811_64811, __Cr_unique_ptr_f81d_af81d, make_unique_T_712, unique_ptr_056d, unique_ptr_7296,
    unique_ptr_8f08, unique_ptr_ba3a, unique_ptr_c981,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__thread::thread::thread;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::StrongMemberTag;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::heap::cppgc_internal::marker::MarkerBase;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_957a, MakeGarbageCollected_ConcurrentlyTraceable,
    MakeGarbageCollected_GCedHolder_ConcurrentlyTraceable, MakeGarbageCollected_GCedHolder_GCed,
    MakeGarbageCollected_GCedHolder_GCedWithCallback, MakeGarbageCollected_GCedHolder_Mixin,
    MakeGarbageCollected_NotConcurrentlyTraceable, MakeGarbageCollected_WeakTableBacking_GCed_ptr,
    MakeGarbageCollected_WeakTableHolder_8ce2,
    cppgc_MakeGarbageCollected_GCedWithCallback_Lambda_AllocationHandle_ref_Lambda_ref_336_50fb2,
    cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_d23d8,
    cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_d441b,
};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_2369a, __Cr_source_location___impl_value_4685e,
    __Cr_source_location___impl_value_65652, __Cr_source_location___impl_value_6da83,
    __Cr_source_location___impl_value_738d3, __Cr_source_location___impl_value_caca7,
    __Cr_source_location___impl_value_f0fab,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperNE_u32_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_ConcurrentMarkingTest;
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
pub struct ConcurrentMarkingTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTest_vtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingTest),
    pub delete: unsafe fn(*mut ConcurrentMarkingTest),
    pub SetUp: unsafe fn(*mut ConcurrentMarkingTest),
    pub TearDown: unsafe fn(*mut ConcurrentMarkingTest),
    pub TestBody: unsafe fn(*mut ConcurrentMarkingTest),
    pub Setup: unsafe fn(*mut ConcurrentMarkingTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentMarkingTest_VTABLE: rt::Const<(rt::VTable<ConcurrentMarkingTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentMarkingTest_vtable {
            destroy: ConcurrentMarkingTest::dtor,
            delete: |p0| unsafe {
                ConcurrentMarkingTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ConcurrentMarkingTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const ConcurrentMarkingTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }

    pub const kNumStep: i32 = 10;

    #[inline]
    pub unsafe fn StartConcurrentGC(this: *mut Self) {
        let heap = Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap));
        Heap::DisableHeapGrowingForTesting(heap);
        Heap::StartIncrementalGarbageCollection(heap, GCConfig::PreciseConcurrentConfig());
        MarkerBase::SetMainThreadMarkingDisabledForTesting(HeapBase::marker(heap as *const HeapBase), true);
    }

    #[inline]
    pub unsafe fn SingleStep(this: *mut Self, stack_state: EmbedderStackState) -> bool {
        let marker =
            HeapBase::marker(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap))
                as *const HeapBase);
        MarkerBase::IncrementalMarkingStepForTesting(marker, stack_state)
    }

    #[inline]
    pub unsafe fn FinishGC(this: *mut Self) {
        let heap = Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap));
        MarkerBase::SetMainThreadMarkingDisabledForTesting(HeapBase::marker(heap as *const HeapBase), false);
        Heap::FinalizeIncrementalGarbageCollectionIfRunning(heap, GCConfig::PreciseConcurrentConfig());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedHolder<T> {
    pub object: BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> GCedHolder<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            object: <BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy>>::internal_new_0c6a5(),
            _of: std::marker::PhantomData,
        }
    }
}

impl GCedHolder<ConcurrentlyTraceable> {
    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_5ffac(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_ConcurrentlyTraceable(visitor, &raw const (*this).object);
    }
}

impl GCedHolder<GCed> {
    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_0d775(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_GCed(visitor, &raw const (*this).object);
    }
}

impl GCedHolder<GCedWithCallback> {
    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_253d5(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_GCedWithCallback_BasicMember_GCedWithCallback_1b63_ref(visitor, &raw const (*this).object);
    }
}

impl GCedHolder<Mixin> {
    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_07e3b(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace::<Mixin>(visitor, &raw const (*this).object);
    }
}

impl GCedHolder<NotConcurrentlyTraceable> {
    #[inline]
    pub unsafe fn local_Trace_Visitor_ptr_const_5b93b(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_NotConcurrentlyTraceable(visitor, &raw const (*this).object);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub child_: BasicMember_GCed_04ec,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { child_: BasicMember_GCed_04ec::internal_new_0c6a5() } }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_GCed(visitor, &raw const (*this).child_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithCallback {
    pub child_: BasicMember_GCedWithCallback_1b63,
}

impl GCedWithCallback {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        callback: ConcurrentMarkingTest_MarkingInConstructionObjects_Test_TestBody_Lambda,
    ) {
        (*this).child_ = BasicMember_GCedWithCallback_1b63::internal_new_0c6a5();
        ConcurrentMarkingTest_MarkingInConstructionObjects_Test_TestBody_Lambda::call(&raw const callback, this);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_GCedWithCallback_BasicMember_GCedWithCallback_1b63_ref(visitor, &raw const (*this).child_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mixin_vtable {
    pub Trace: unsafe fn(*const Mixin, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mixin {
    pub base: GarbageCollectedMixin,
    pub child_: BasicMember_Mixin_4b7b,
}

pub static Mixin_VTABLE: rt::Const<(rt::VTable<Mixin_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Mixin_vtable { Trace: Mixin::Trace },
},));

impl Mixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: GarbageCollectedMixin::new(), child_: BasicMember_Mixin_4b7b::internal_new_0c6a5() };
        this.base.vptr = &raw const Mixin_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace::<Self>(visitor, &raw const (*this).child_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin_vtable {
    pub Trace: unsafe fn(*const GCedWithMixin, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin {
    pub base: Mixin,
}

pub static GCedWithMixin_VTABLE: rt::Const<(rt::VTable<GCedWithMixin_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedWithMixin_vtable { Trace: GCedWithMixin::Trace },
},));

impl GCedWithMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Mixin::new() };
        this.base.base.vptr = &raw const GCedWithMixin_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) { Mixin::Trace(this as *const Mixin, visitor); }
}

// The following tests below check for data races during concurrent marking.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTest_MarkingObjects_Test {
    pub base: ConcurrentMarkingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTest_MarkingObjects_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingTest_MarkingObjects_Test),
    pub delete: unsafe fn(*mut ConcurrentMarkingTest_MarkingObjects_Test),
    pub SetUp: unsafe fn(*mut ConcurrentMarkingTest_MarkingObjects_Test),
    pub TearDown: unsafe fn(*mut ConcurrentMarkingTest_MarkingObjects_Test),
    pub TestBody: unsafe fn(*mut ConcurrentMarkingTest_MarkingObjects_Test),
    pub Setup: unsafe fn(*mut ConcurrentMarkingTest_MarkingObjects_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentMarkingTest_MarkingObjects_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentMarkingTest_MarkingObjects_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentMarkingTest_MarkingObjects_Test_vtable {
        destroy: ConcurrentMarkingTest_MarkingObjects_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentMarkingTest_MarkingObjects_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentMarkingTest_MarkingObjects_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentMarkingTest_MarkingObjects_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentMarkingTest::ctor(this as *mut ConcurrentMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentMarkingTest_MarkingObjects_Test_VTABLE.0.0.slots as *const rt::Table;
        // The following tests below check for data races during concurrent marking.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ConcurrentMarkingTest::StartConcurrentGC(this as *mut ConcurrentMarkingTest);
        rt::local!(root, BasicPersistent_GCedHolder_GCed_7fe2);
        BasicPersistent_GCedHolder_GCed_7fe2::ctor_GCedHolder_GCed_ptr(
            root,
            MakeGarbageCollected_GCedHolder_GCed(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4685e.p() }),
        );
        let _root = rt::guard(root);
        let mut last_object = &raw mut (*BasicPersistent_GCedHolder_GCed_7fe2::op_arrow(root)).object;
        for _ in 0..ConcurrentMarkingTest::kNumStep {
            for _ in 0..ConcurrentMarkingTest::kNumStep {
                BasicMember_GCed_04ec::internal_op_assign_T_b2b1d(
                    last_object,
                    cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_d441b(TestWithHeap::GetAllocationHandle(
                        &raw const (*this).base.base,
                    )),
                );
                last_object = &raw mut (*BasicMember_GCed_04ec::internal_op_arrow_const_48e79(last_object)).child_;
            }
            // Use SingleStep to re-post concurrent jobs.
            ConcurrentMarkingTest::SingleStep(
                this as *mut ConcurrentMarkingTest,
                embedder_stack_state::kNoHeapPointers,
            );
        }
        ConcurrentMarkingTest::FinishGC(this as *mut ConcurrentMarkingTest);
    }
}

pub static ConcurrentMarkingTest_MarkingObjects_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConcurrentMarkingTest_MarkingObjects_Test_test_info_() {
    *ConcurrentMarkingTest_MarkingObjects_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_8f08);
            <basic_string<i8>>::ctor_0(t_1.p(), c"ConcurrentMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"MarkingObjects".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        100,
                    );
                    t_2.live()
                },
                GetTypeId_ConcurrentMarkingTest(),
                SuiteApiResolver::<ConcurrentMarkingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                    c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                    100,
                ),
                SuiteApiResolver::<ConcurrentMarkingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                    c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                    100,
                ),
                unique_ptr_8f08::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConcurrentMarkingTest_MarkingObjects_Test>>(
                        TestFactoryImpl::<ConcurrentMarkingTest_MarkingObjects_Test>::internal_new_bbc14(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ConcurrentMarkingTest_MarkingObjects_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConcurrentMarkingTest::dtor(this as *mut ConcurrentMarkingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTest_MarkingInConstructionObjects_Test {
    pub base: ConcurrentMarkingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTest_MarkingInConstructionObjects_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingTest_MarkingInConstructionObjects_Test),
    pub delete: unsafe fn(*mut ConcurrentMarkingTest_MarkingInConstructionObjects_Test),
    pub SetUp: unsafe fn(*mut ConcurrentMarkingTest_MarkingInConstructionObjects_Test),
    pub TearDown: unsafe fn(*mut ConcurrentMarkingTest_MarkingInConstructionObjects_Test),
    pub TestBody: unsafe fn(*mut ConcurrentMarkingTest_MarkingInConstructionObjects_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentMarkingTest_MarkingInConstructionObjects_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentMarkingTest_MarkingInConstructionObjects_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentMarkingTest_MarkingInConstructionObjects_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentMarkingTest_MarkingInConstructionObjects_Test_vtable {
        destroy: ConcurrentMarkingTest_MarkingInConstructionObjects_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentMarkingTest_MarkingInConstructionObjects_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentMarkingTest_MarkingInConstructionObjects_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentMarkingTest_MarkingInConstructionObjects_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentMarkingTest::ctor(this as *mut ConcurrentMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentMarkingTest_MarkingInConstructionObjects_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ConcurrentMarkingTest::StartConcurrentGC(this as *mut ConcurrentMarkingTest);
        rt::local!(root, BasicPersistent_1e16);
        BasicPersistent_1e16::ctor_GCedHolder_GCedWithCallback_ptr(
            root,
            MakeGarbageCollected_GCedHolder_GCedWithCallback(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f0fab.p() }),
        );
        let _root = rt::guard(root);
        let mut last_object = &raw mut (*BasicPersistent_1e16::op_arrow(root)).object;
        for _ in 0..ConcurrentMarkingTest::kNumStep {
            for _ in 0..ConcurrentMarkingTest::kNumStep {
                cppgc_MakeGarbageCollected_GCedWithCallback_Lambda_AllocationHandle_ref_Lambda_ref_336_50fb2(
                    TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                    &mut ConcurrentMarkingTest_MarkingInConstructionObjects_Test_TestBody_Lambda {
                        last_object: &raw mut last_object,
                    },
                );
            }
            // Use SingleStep to re-post concurrent jobs.
            ConcurrentMarkingTest::SingleStep(
                this as *mut ConcurrentMarkingTest,
                embedder_stack_state::kNoHeapPointers,
            );
        }
        ConcurrentMarkingTest::FinishGC(this as *mut ConcurrentMarkingTest);
    }
}

pub static ConcurrentMarkingTest_MarkingInConstructionObjects_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentMarkingTest_MarkingInConstructionObjects_Test_test_info_() {
    *ConcurrentMarkingTest_MarkingInConstructionObjects_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c981);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConcurrentMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MarkingInConstructionObjects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    116,
                );
                t_2.live()
            },
            GetTypeId_ConcurrentMarkingTest(),
            SuiteApiResolver::<ConcurrentMarkingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                116,
            ),
            SuiteApiResolver::<ConcurrentMarkingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                116,
            ),
            unique_ptr_c981::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConcurrentMarkingTest_MarkingInConstructionObjects_Test>>(
                    TestFactoryImpl::<ConcurrentMarkingTest_MarkingInConstructionObjects_Test>::internal_new_a04bb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentMarkingTest_MarkingInConstructionObjects_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConcurrentMarkingTest::dtor(this as *mut ConcurrentMarkingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTest_MarkingInConstructionObjects_Test_TestBody_Lambda {
    pub last_object: *mut *mut BasicMember_GCedWithCallback_1b63,
}

impl ConcurrentMarkingTest_MarkingInConstructionObjects_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithCallback) {
        BasicMember_GCedWithCallback_1b63::internal_op_assign_T_b2b1d(*(*this).last_object, obj);
        *(*this).last_object =
            &raw mut (*BasicMember_GCedWithCallback_1b63::internal_op_arrow_const_48e79(*(*this).last_object)).child_;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTest_MarkingMixinObjects_Test {
    pub base: ConcurrentMarkingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTest_MarkingMixinObjects_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingTest_MarkingMixinObjects_Test),
    pub delete: unsafe fn(*mut ConcurrentMarkingTest_MarkingMixinObjects_Test),
    pub SetUp: unsafe fn(*mut ConcurrentMarkingTest_MarkingMixinObjects_Test),
    pub TearDown: unsafe fn(*mut ConcurrentMarkingTest_MarkingMixinObjects_Test),
    pub TestBody: unsafe fn(*mut ConcurrentMarkingTest_MarkingMixinObjects_Test),
    pub Setup:
        unsafe fn(*mut ConcurrentMarkingTest_MarkingMixinObjects_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentMarkingTest_MarkingMixinObjects_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentMarkingTest_MarkingMixinObjects_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentMarkingTest_MarkingMixinObjects_Test_vtable {
        destroy: ConcurrentMarkingTest_MarkingMixinObjects_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentMarkingTest_MarkingMixinObjects_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentMarkingTest_MarkingMixinObjects_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentMarkingTest_MarkingMixinObjects_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentMarkingTest::ctor(this as *mut ConcurrentMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentMarkingTest_MarkingMixinObjects_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ConcurrentMarkingTest::StartConcurrentGC(this as *mut ConcurrentMarkingTest);
        rt::local!(root, BasicPersistent_GCedHolder_Mixin_1b77);
        BasicPersistent_GCedHolder_Mixin_1b77::ctor_GCedHolder_Mixin_ptr(
            root,
            MakeGarbageCollected_GCedHolder_Mixin(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2369a.p() }),
        );
        let _root = rt::guard(root);
        let mut last_object = &raw mut (*BasicPersistent_GCedHolder_Mixin_1b77::op_arrow(root)).object;
        for _ in 0..ConcurrentMarkingTest::kNumStep {
            for _ in 0..ConcurrentMarkingTest::kNumStep {
                BasicMember_Mixin_4b7b::internal_op_assign_T_b2b1d(
                    last_object,
                    cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_d23d8(
                        TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                    ) as *mut Mixin,
                );
                last_object = &raw mut (*BasicMember_Mixin_4b7b::internal_op_arrow_const_48e79(last_object)).child_;
            }
            // Use SingleStep to re-post concurrent jobs.
            ConcurrentMarkingTest::SingleStep(
                this as *mut ConcurrentMarkingTest,
                embedder_stack_state::kNoHeapPointers,
            );
        }
        ConcurrentMarkingTest::FinishGC(this as *mut ConcurrentMarkingTest);
    }
}

pub static ConcurrentMarkingTest_MarkingMixinObjects_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConcurrentMarkingTest_MarkingMixinObjects_Test_test_info_() {
    *ConcurrentMarkingTest_MarkingMixinObjects_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ba3a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConcurrentMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MarkingMixinObjects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    135,
                );
                t_2.live()
            },
            GetTypeId_ConcurrentMarkingTest(),
            SuiteApiResolver::<ConcurrentMarkingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver::<ConcurrentMarkingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                135,
            ),
            unique_ptr_ba3a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConcurrentMarkingTest_MarkingMixinObjects_Test>>(
                    TestFactoryImpl::<ConcurrentMarkingTest_MarkingMixinObjects_Test>::internal_new_e40e0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentMarkingTest_MarkingMixinObjects_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConcurrentMarkingTest::dtor(this as *mut ConcurrentMarkingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentlyTraceable {
    pub _empty: u8,
}

impl ConcurrentlyTraceable {
    #[inline]
    pub unsafe fn Trace(self, p1: *mut Visitor) {
        *ConcurrentlyTraceable_trace_counter.p() = (*ConcurrentlyTraceable_trace_counter.p()).wrapping_add(1);
    }
}

pub static ConcurrentlyTraceable_trace_counter: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NotConcurrentlyTraceable {
    pub _empty: u8,
}

impl NotConcurrentlyTraceable {
    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        if ((**(visitor as *const *const Visitor_vtable)).DeferTraceToMutatorThreadIfConcurrent)(
            visitor,
            this as *const rt::c_void,
            NotConcurrentlyTraceable_Trace_Lambda::to_fn(&NotConcurrentlyTraceable_Trace_Lambda { _empty: 0 }),
            size_of::<Self>(),
        ) {
            return;
        }
        *NotConcurrentlyTraceable_trace_counter.p() = (*NotConcurrentlyTraceable_trace_counter.p()).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NotConcurrentlyTraceable_Trace_Lambda {
    pub _empty: u8,
}

impl NotConcurrentlyTraceable_Trace_Lambda {
    #[inline]
    pub unsafe fn __invoke(p1: *mut Visitor, p2: *const rt::c_void) { Self::call(std::ptr::null::<Self>(), p1, p2); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut Visitor, *const rt::c_void)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut Visitor, p2: *const rt::c_void) {
        *NotConcurrentlyTraceable_trace_counter.p() = (*NotConcurrentlyTraceable_trace_counter.p()).wrapping_add(1);
    }
}

pub static NotConcurrentlyTraceable_trace_counter: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test {
    pub base: ConcurrentMarkingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test),
    pub delete: unsafe fn(*mut ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test),
    pub SetUp: unsafe fn(*mut ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test),
    pub TearDown: unsafe fn(*mut ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test),
    pub TestBody: unsafe fn(*mut ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test_vtable {
        destroy: ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentMarkingTest::ctor(this as *mut ConcurrentMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(root, BasicPersistent_9da4);
        BasicPersistent_9da4::ctor_GCedHolder_ConcurrentlyTraceable_ptr(
            root,
            MakeGarbageCollected_GCedHolder_ConcurrentlyTraceable(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_65652.p() }),
        );
        let _root = rt::guard(root);
        let a_1 =
            MakeGarbageCollected_ConcurrentlyTraceable(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        BasicMember_cfe0::internal_op_assign_T_b2b1d(&raw mut (*BasicPersistent_9da4::op_arrow(root)).object, a_1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"ConcurrentlyTraceable::trace_counter".as_ptr(),
                &0,
                ConcurrentlyTraceable_trace_counter.p(),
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
                        c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        ConcurrentMarkingTest::StartConcurrentGC(this as *mut ConcurrentMarkingTest);
        MarkerBase::WaitForConcurrentMarkingForTesting(
            (*TestWithHeap::GetMarkerRef(&raw mut (*this).base.base)).op_arrow(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"ConcurrentlyTraceable::trace_counter".as_ptr(),
                &0,
                ConcurrentlyTraceable_trace_counter.p(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        ConcurrentMarkingTest::FinishGC(this as *mut ConcurrentMarkingTest);
    }
}

pub static ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test_test_info_() {
    *ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4811_64811);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConcurrentMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConcurrentlyTraceableObjectIsTracedConcurrently".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            GetTypeId_ConcurrentMarkingTest(),
            SuiteApiResolver::<ConcurrentMarkingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<ConcurrentMarkingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                178,
            ),
            __Cr_unique_ptr_4811_64811::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test>,
                >(TestFactoryImpl::<
                    ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test,
                >::internal_new_7d822());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentMarkingTest_ConcurrentlyTraceableObjectIsTracedConcurrently_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConcurrentMarkingTest::dtor(this as *mut ConcurrentMarkingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test {
    pub base: ConcurrentMarkingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test),
    pub delete: unsafe fn(*mut ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test),
    pub SetUp: unsafe fn(*mut ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test),
    pub TearDown: unsafe fn(*mut ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test),
    pub TestBody: unsafe fn(*mut ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test_vtable {
        destroy: ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentMarkingTest::ctor(this as *mut ConcurrentMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(root, BasicPersistent_7b03);
        BasicPersistent_7b03::ctor_GCedHolder_NotConcurrentlyTraceable_ptr(
            root,
            MakeGarbageCollected_957a(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_738d3.p() }),
        );
        let _root = rt::guard(root);
        let a_1 = MakeGarbageCollected_NotConcurrentlyTraceable(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        BasicMember_992f::internal_op_assign_T_b2b1d(&raw mut (*BasicPersistent_7b03::op_arrow(root)).object, a_1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"NotConcurrentlyTraceable::trace_counter".as_ptr(),
                &0,
                NotConcurrentlyTraceable_trace_counter.p(),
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
                        c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        ConcurrentMarkingTest::StartConcurrentGC(this as *mut ConcurrentMarkingTest);
        MarkerBase::WaitForConcurrentMarkingForTesting(
            (*TestWithHeap::GetMarkerRef(&raw mut (*this).base.base)).op_arrow(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"NotConcurrentlyTraceable::trace_counter".as_ptr(),
                &0,
                NotConcurrentlyTraceable_trace_counter.p(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                        201,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        ConcurrentMarkingTest::FinishGC(this as *mut ConcurrentMarkingTest);
    }
}

pub static ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test_test_info_() {
    *ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7296);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConcurrentMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NotConcurrentlyTraceableObjectIsNotTracedConcurrently".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    192,
                );
                t_2.live()
            },
            GetTypeId_ConcurrentMarkingTest(),
            SuiteApiResolver::<ConcurrentMarkingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<ConcurrentMarkingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                192,
            ),
            unique_ptr_7296::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test>,
                >(TestFactoryImpl::<
                    ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test,
                >::internal_new_c8847());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentMarkingTest_NotConcurrentlyTraceableObjectIsNotTracedConcurrently_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConcurrentMarkingTest::dtor(this as *mut ConcurrentMarkingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakTableBacking {
    pub value_: BasicMember_GCed_06c3,
}

impl WeakTableBacking {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: *mut GCed) {
        BasicMember_GCed_06c3::internal_ctor_T_5f805(&raw mut (*this).value_, value);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::TraceStrongly_GCed(visitor, &raw const (*this).value_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakTable {
    pub backing_: BasicMember_WeakTableBacking_69b1,
}

pub static WeakTable_kSyncPoint: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"cppgc.ConcurrentMarkingTest.TraceWeakTable".as_ptr(),
        __size_: 42,
        _of: std::marker::PhantomData,
    });

pub static WeakTable_kAfterTraceSyncPoint: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"cppgc.ConcurrentMarkingTest.AfterTraceWeakTable".as_ptr(),
        __size_: 47,
        _of: std::marker::PhantomData,
    });

impl WeakTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { backing_: BasicMember_WeakTableBacking_69b1::internal_new_0c6a5() } }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, handle: *mut AllocationHandle) {
        BasicMember_WeakTableBacking_69b1::internal_ctor_T_5f805(
            &raw mut (*this).backing_,
            MakeGarbageCollected_WeakTableBacking_GCed_ptr(
                handle,
                &mut cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_d441b(handle),
            ),
        );
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        let backing = BasicMember_WeakTableBacking_69b1::internal_Get_const_8bca7(&raw const (*this).backing_)
            as *const WeakTableBacking;
        SynchronizationPointSupport::BlockIfRequested(SynchronizationPointSupport::Get(), *WeakTable_kSyncPoint.p());
        Visitor::TraceWeakContainer_WeakTableBacking(
            visitor,
            backing,
            Some(Self::WeakCallback),
            this as *const rt::c_void,
        );
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            *WeakTable_kAfterTraceSyncPoint.p(),
        );
    }

    #[inline]
    pub unsafe fn Swap(this: *mut Self, other: *mut Self) {
        BasicMember_WeakTableBacking_69b1::internal_Swap_T_250_74b93(
            &raw mut (*this).backing_,
            &raw mut (*other).backing_,
        );
        Self::WriteBarrier(&raw mut (*this).backing_);
        Self::WriteBarrier(&raw mut (*other).backing_);
    }

    #[inline(never)]
    pub unsafe fn begin(this: *const Self) -> *const BasicMember_GCed_06c3 {
        &raw const (*BasicMember_WeakTableBacking_69b1::internal_op_arrow_const_48e79(&raw const (*this).backing_))
            .value_
    }

    #[inline]
    pub unsafe fn WeakCallback(broker: *const LivenessBroker, data: *const rt::c_void) {
        let self_ = data as *const Self;
        if BasicMember_WeakTableBacking_69b1::to_bool(&raw const (*self_).backing_)
            && !LivenessBroker::IsHeapObjectAlive_GCed_BasicMember_GCed_06c3_ref(
                broker,
                &raw const (*BasicMember_WeakTableBacking_69b1::internal_op_arrow_const_48e79(
                    &raw const (*self_).backing_,
                ))
                .value_,
            )
        {
            BasicMember_GCed_06c3::internal_Clear_57ac1(
                &raw mut (*BasicMember_WeakTableBacking_69b1::internal_op_arrow_const_48e79(
                    &raw const (*self_).backing_,
                ))
                .value_,
            );
        }
    }

    #[inline]
    pub unsafe fn WriteBarrier(slot: *mut BasicMember_WeakTableBacking_69b1) {
        let value = BasicMember_WeakTableBacking_69b1::internal_Get_const_8bca7(slot);
        if value.is_null() {
            return;
        }
        let mut params = WriteBarrier_Params::new();
        let barrier_type = HeapConsistency::GetWriteBarrierType_WeakTableBacking_d8c5(slot, &raw mut params);
        if barrier_type == write_barrier_type::kMarking {
            HeapConsistency::DijkstraWriteBarrier(&raw const params, value as *const rt::c_void);
        }
        if HeapConsistency::GetWriteBarrierType(value as *const rt::c_void, &raw mut params)
            == write_barrier_type::kMarking
        {
            HeapConsistency::SteeleWriteBarrier(&raw const params, value as *const rt::c_void);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakTableHolder {
    pub table: WeakTable,
}

impl WeakTableHolder {
    #[inline(never)]
    pub unsafe fn ctor(this: *mut Self, handle: *mut AllocationHandle) {
        WeakTable::ctor(&raw mut (*this).table, handle);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_WeakTable(visitor, &raw const (*this).table);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTrait_WeakTableBacking {
    pub _empty: u8,
}

impl TraceTrait_WeakTableBacking {
    #[inline]
    pub unsafe fn GetWeakTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: None }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test {
    pub base: ConcurrentMarkingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test),
    pub delete: unsafe fn(*mut ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test),
    pub SetUp: unsafe fn(*mut ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test),
    pub TearDown: unsafe fn(*mut ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test),
    pub TestBody: unsafe fn(*mut ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test_vtable {
        destroy: ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentMarkingTest::ctor(this as *mut ConcurrentMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Regression test: https://crbug.com/575143870.
        let sync_points = SynchronizationPointSupport::Get();
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_string_view_0(t_1.p(), *WeakTable_kSyncPoint.p(), rt::zeroed!(allocator<i8>));
            SynchronizationPointSupport::RequestBlockAt(
                sync_points,
                t_1.live(),
                ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test_TestBody_kTimeout,
            );
        }
        rt::local!(holder, BasicPersistent<WeakTableHolder, StrongPersistentPolicy>);
        BasicPersistent::<WeakTableHolder, StrongPersistentPolicy>::ctor_WeakTableHolder_ptr(
            holder,
            MakeGarbageCollected_WeakTableHolder_8ce2(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6da83.p() }),
        );
        let _holder = rt::guard(holder);
        let mut stack_table = WeakTable::new();
        rt::local!(testing_heap, StandaloneTestingHeap);
        StandaloneTestingHeap::ctor(testing_heap, TestWithHeap::GetHeapHandle(&raw const (*this).base.base));
        StandaloneTestingHeap::StartGarbageCollection(testing_heap);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SynchronizationPointSupport::WaitUntilBlocked(
                    sync_points,
                    *WeakTable_kSyncPoint.p(),
                    ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test_TestBody_kTimeout,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        314,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sync_points->WaitUntilBlocked(WeakTable::kSyncPoint, kTimeout)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        WeakTable::Swap(
            &raw mut (*BasicPersistent::<WeakTableHolder, StrongPersistentPolicy>::op_arrow(holder)).table,
            &raw mut stack_table,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SynchronizationPointSupport::Resume(
                    sync_points,
                    *WeakTable_kSyncPoint.p(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        318,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sync_points->Resume(WeakTable::kSyncPoint)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
        }
        StandaloneTestingHeap::FinalizeGarbageCollection(testing_heap, embedder_stack_state::kNoHeapPointers);
        TestWithHeap::ConservativeGC(&raw mut (*this).base.base);
    }
}

pub static ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test_test_info_() {
    *ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f81d_af81d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConcurrentMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SwapWeakTableWithStackDuringConcurrentMarking".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    299,
                );
                t_2.live()
            },
            GetTypeId_ConcurrentMarkingTest(),
            SuiteApiResolver::<ConcurrentMarkingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                299,
            ),
            SuiteApiResolver::<ConcurrentMarkingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                299,
            ),
            __Cr_unique_ptr_f81d_af81d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test>,
                >(TestFactoryImpl::<
                    ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test,
                >::internal_new_9a19d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConcurrentMarkingTest::dtor(this as *mut ConcurrentMarkingTest); }
}

/// Regression test: https://crbug.com/575143870.
pub const ConcurrentMarkingTest_SwapWeakTableWithStackDuringConcurrentMarking_Test_TestBody_kTimeout: TimeDelta =
    TimeDelta { delta_: 5000000 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test {
    pub base: ConcurrentMarkingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test),
    pub delete: unsafe fn(*mut ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test),
    pub SetUp: unsafe fn(*mut ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test),
    pub TearDown: unsafe fn(*mut ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test),
    pub TestBody: unsafe fn(*mut ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_vtable {
        destroy: ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentMarkingTest::ctor(this as *mut ConcurrentMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Regression test: https://crbug.com/578064662.
        let sync_points = SynchronizationPointSupport::Get();
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_string_view_0(t_1.p(), *WeakTable_kSyncPoint.p(), rt::zeroed!(allocator<i8>));
            SynchronizationPointSupport::RequestBlockAt(
                sync_points,
                t_1.live(),
                ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_kTimeout,
            );
        }
        {
            let mut t_3 = rt::room!(
                ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_335
            );
            rt::temp!(t_2, thread);
            thread::__Cr_ctor_Lambda_0_Lambda_ref_218_39e51(t_2.p(), {
                t_3 = ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_335 { sync_points };
                &raw mut t_3
            });
            join(t_2.live());
        }
        rt::local!(holder, BasicPersistent<WeakTableHolder, StrongPersistentPolicy>);
        BasicPersistent::<WeakTableHolder, StrongPersistentPolicy>::ctor_WeakTableHolder_ptr(
            holder,
            MakeGarbageCollected_WeakTableHolder_8ce2(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_caca7.p() }),
        );
        let _holder = rt::guard(holder);
        let it = WeakTable::begin(
            &raw const (*BasicPersistent::<WeakTableHolder, StrongPersistentPolicy>::op_arrow(holder)).table,
        );
        rt::local!(testing_heap, StandaloneTestingHeap);
        StandaloneTestingHeap::ctor(testing_heap, TestWithHeap::GetHeapHandle(&raw const (*this).base.base));
        StandaloneTestingHeap::StartGarbageCollection(testing_heap);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SynchronizationPointSupport::WaitUntilBlocked(
                    sync_points,
                    *WeakTable_kSyncPoint.p(),
                    ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_kTimeout,
                )),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        346,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sync_points->WaitUntilBlocked(WeakTable::kSyncPoint, kTimeout)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        // This helper thread is only used for determining the order of execution
        // between the main thread and the concurrent marker, so that we can reliably
        // hit the race.
        rt::local!(helper, thread);
        thread::__Cr_ctor_Lambda_0_Lambda_ref_218_f9ffe(
            helper,
            &mut ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_351 {
                sync_points,
            },
        );
        let _helper = rt::guard(helper);
        StandaloneTestingHeap::FinalizeGarbageCollection(testing_heap, embedder_stack_state::kMayContainHeapPointers);
        join(helper);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_819db::<GCed>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"it->Get()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &BasicMember_GCed_06c3::internal_Get_const_8bca7(it),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                        367,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_test_info_() {
    *ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_056d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ConcurrentMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakTableOnStackDuringConcurrentMarkingIsStrongified".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    326,
                );
                t_2.live()
            },
            GetTypeId_ConcurrentMarkingTest(),
            SuiteApiResolver::<ConcurrentMarkingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                326,
            ),
            SuiteApiResolver::<ConcurrentMarkingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                326,
            ),
            unique_ptr_056d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test>,
                >(TestFactoryImpl::<
                    ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test,
                >::internal_new_b2e96());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConcurrentMarkingTest::dtor(this as *mut ConcurrentMarkingTest); }
}

/// Regression test: https://crbug.com/578064662.
pub const ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_kTimeout: TimeDelta =
    TimeDelta { delta_: 5000000 };

pub static ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_kConservativeSyncPoint: rt::Const<basic_string_view<i8, char_traits_i8>> = rt::Const::new(basic_string_view::<i8, char_traits_i8> { __data_: c"ConservativeMarkingVisitor::VisitFullyConstructedConservatively".as_ptr(), __size_: 63, _of: std::marker::PhantomData });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_335 {
    pub sync_points: *mut SynchronizationPointSupport,
}

impl ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_335 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            SynchronizationPointSupport::RequestBlockAt(
                (*this).sync_points,
                {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), *ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_kConservativeSyncPoint.p(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_kTimeout,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_351 {
    pub sync_points: *mut SynchronizationPointSupport,
}

impl ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_351 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation { assertion_result: AssertionResult::new_bool_0(SynchronizationPointSupport::WaitUntilBlocked((*this).sync_points, *ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_kConservativeSyncPoint.p(), ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_kTimeout)), expected_result: true };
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
                            __data_: c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        353,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sync_points->WaitUntilBlocked(kConservativeSyncPoint, kTimeout)".as_ptr(),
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
            rt::temp!(t_5, basic_string<i8>);
            SynchronizationPointSupport::RequestBlockAt(
                (*this).sync_points,
                {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_5.p(),
                        *WeakTable_kAfterTraceSyncPoint.p(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_5.live()
                },
                ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_kTimeout,
            );
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SynchronizationPointSupport::Resume(
                    (*this).sync_points,
                    *WeakTable_kSyncPoint.p(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        356,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sync_points->Resume(WeakTable::kSyncPoint)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SynchronizationPointSupport::WaitUntilBlocked(
                    (*this).sync_points,
                    *WeakTable_kAfterTraceSyncPoint.p(),
                    ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_kTimeout,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        358,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sync_points->WaitUntilBlocked(WeakTable::kAfterTraceSyncPoint, kTimeout)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SynchronizationPointSupport::Resume(
                    (*this).sync_points,
                    *WeakTable_kAfterTraceSyncPoint.p(),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        359,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sync_points->Resume(WeakTable::kAfterTraceSyncPoint)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation { assertion_result: AssertionResult::new_bool_0(SynchronizationPointSupport::Resume((*this).sync_points, *ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_kConservativeSyncPoint.p())), expected_result: true };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, basic_string<i8>);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        360,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sync_points->Resume(kConservativeSyncPoint)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
                return;
            }
        }
    }
}
