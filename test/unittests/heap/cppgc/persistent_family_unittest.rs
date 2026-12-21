// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/persistent-family-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::{New, make_garbage_collected};
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::heap::{Heap, HeapOptions};
use crate::include::cppgc::internal::persistent_node::{CrossThreadPersistentRegion, PersistentRegion};
use crate::include::cppgc::internal::pointer_policies::{
    DijkstraWriteBarrierPolicy, NoWriteBarrierPolicy, StrongCrossThreadPersistentPolicy, StrongPersistentPolicy,
    WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::{BasicPersistent, eq, ne};
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::sentinel_pointer::{SENTINEL_POINTER, SENTINEL_POINTER_STATIC, SentinelPointer};
use crate::include::cppgc::trace_trait::{DynTrace, Trace, TraceDescriptor};
use crate::include::cppgc::visitor::{RootVisitor, Visitor};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrPersistentDeathTestCheckCreationThreadTest, UniquePtrPersistentTestClearOnHeapDestructionTest,
    UniquePtrPersistentTestClearTest, UniquePtrPersistentTestCopyAssignmentTest, UniquePtrPersistentTestCopyCtorTest,
    UniquePtrPersistentTestEmptyPersistentConstructDestructWithoutCompleteTypeTest,
    UniquePtrPersistentTestEqualityTestTest, UniquePtrPersistentTestExplicitDowncastTest,
    UniquePtrPersistentTestHeterogeneousConversionTest, UniquePtrPersistentTestImplicitUpcastTest,
    UniquePtrPersistentTestLocalizedPersistentTest, UniquePtrPersistentTestLockTest,
    UniquePtrPersistentTestMemberAssignmentTest, UniquePtrPersistentTestMemberCtorTest,
    UniquePtrPersistentTestMoveAssignmentTest, UniquePtrPersistentTestMoveCtorTest,
    UniquePtrPersistentTestNullStateAssignmentTest, UniquePtrPersistentTestNullStateCtorTest,
    UniquePtrPersistentTestObjectReclaimedAfterClearedPersistentTest,
    UniquePtrPersistentTestPersistentRetainsObjectTest, UniquePtrPersistentTestPersistentTraceLocationTest,
    UniquePtrPersistentTestRawAssignmentTest, UniquePtrPersistentTestRawCtorTest, UniquePtrPersistentTestReleaseTest,
    UniquePtrPersistentTestTraceStrongTest, UniquePtrPersistentTestTraceWeakTest,
    UniquePtrPersistentTestWeakPersistentDoesNotRetainObjectTest, allocator, default_delete, make_unique, shared_ptr,
    unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::vector::{
    VectorFn, VectorGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy,
    VectorGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy,
    VectorGCedBasicPersistentGCedStrongPersistentPolicy, VectorGCedBasicPersistentGCedWeakPersistentPolicy,
};
use crate::opaque::{IncompleteType, StrongMemberTag, UntracedMemberTag, WeakMemberTag};
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::heap::cppgc_internal::heap;
use crate::src::heap::cppgc_internal::globals::MB;
use crate::src::heap::cppgc_internal::liveness_broker::LivenessBrokerFactory;
use crate::src::heap::cppgc_internal::visitor::RootVisitorBase;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_100_VALUE, SOURCE_LOCATION_IMPL_101_VALUE, SOURCE_LOCATION_IMPL_102_VALUE,
    SOURCE_LOCATION_IMPL_108_VALUE, SOURCE_LOCATION_IMPL_109_VALUE, SOURCE_LOCATION_IMPL_110_VALUE,
    SOURCE_LOCATION_IMPL_111_VALUE, SOURCE_LOCATION_IMPL_112_VALUE, SOURCE_LOCATION_IMPL_113_VALUE,
    SOURCE_LOCATION_IMPL_114_VALUE, SOURCE_LOCATION_IMPL_120_VALUE, SOURCE_LOCATION_IMPL_123_VALUE,
    SOURCE_LOCATION_IMPL_124_VALUE, SOURCE_LOCATION_IMPL_126_VALUE, SOURCE_LOCATION_IMPL_127_VALUE,
    SOURCE_LOCATION_IMPL_128_VALUE, SOURCE_LOCATION_IMPL_129_VALUE, SOURCE_LOCATION_IMPL_12_VALUE,
    SOURCE_LOCATION_IMPL_133_VALUE, SOURCE_LOCATION_IMPL_134_VALUE, SOURCE_LOCATION_IMPL_135_VALUE,
    SOURCE_LOCATION_IMPL_136_VALUE, SOURCE_LOCATION_IMPL_137_VALUE, SOURCE_LOCATION_IMPL_138_VALUE,
    SOURCE_LOCATION_IMPL_139_VALUE, SOURCE_LOCATION_IMPL_13_VALUE, SOURCE_LOCATION_IMPL_144_VALUE,
    SOURCE_LOCATION_IMPL_147_VALUE, SOURCE_LOCATION_IMPL_151_VALUE, SOURCE_LOCATION_IMPL_152_VALUE,
    SOURCE_LOCATION_IMPL_154_VALUE, SOURCE_LOCATION_IMPL_156_VALUE, SOURCE_LOCATION_IMPL_157_VALUE,
    SOURCE_LOCATION_IMPL_15_VALUE, SOURCE_LOCATION_IMPL_160_VALUE, SOURCE_LOCATION_IMPL_167_VALUE,
    SOURCE_LOCATION_IMPL_169_VALUE, SOURCE_LOCATION_IMPL_16_VALUE, SOURCE_LOCATION_IMPL_171_VALUE,
    SOURCE_LOCATION_IMPL_173_VALUE, SOURCE_LOCATION_IMPL_176_VALUE, SOURCE_LOCATION_IMPL_179_VALUE,
    SOURCE_LOCATION_IMPL_17_VALUE, SOURCE_LOCATION_IMPL_185_VALUE, SOURCE_LOCATION_IMPL_186_VALUE,
    SOURCE_LOCATION_IMPL_188_VALUE, SOURCE_LOCATION_IMPL_190_VALUE, SOURCE_LOCATION_IMPL_192_VALUE,
    SOURCE_LOCATION_IMPL_194_VALUE, SOURCE_LOCATION_IMPL_19_VALUE, SOURCE_LOCATION_IMPL_200_VALUE,
    SOURCE_LOCATION_IMPL_201_VALUE, SOURCE_LOCATION_IMPL_202_VALUE, SOURCE_LOCATION_IMPL_204_VALUE,
    SOURCE_LOCATION_IMPL_206_VALUE, SOURCE_LOCATION_IMPL_207_VALUE, SOURCE_LOCATION_IMPL_208_VALUE,
    SOURCE_LOCATION_IMPL_20_VALUE, SOURCE_LOCATION_IMPL_212_VALUE, SOURCE_LOCATION_IMPL_216_VALUE,
    SOURCE_LOCATION_IMPL_217_VALUE, SOURCE_LOCATION_IMPL_219_VALUE, SOURCE_LOCATION_IMPL_222_VALUE,
    SOURCE_LOCATION_IMPL_223_VALUE, SOURCE_LOCATION_IMPL_226_VALUE, SOURCE_LOCATION_IMPL_227_VALUE,
    SOURCE_LOCATION_IMPL_229_VALUE, SOURCE_LOCATION_IMPL_22_VALUE, SOURCE_LOCATION_IMPL_230_VALUE,
    SOURCE_LOCATION_IMPL_234_VALUE, SOURCE_LOCATION_IMPL_236_VALUE, SOURCE_LOCATION_IMPL_239_VALUE,
    SOURCE_LOCATION_IMPL_242_VALUE, SOURCE_LOCATION_IMPL_243_VALUE, SOURCE_LOCATION_IMPL_244_VALUE,
    SOURCE_LOCATION_IMPL_245_VALUE, SOURCE_LOCATION_IMPL_246_VALUE, SOURCE_LOCATION_IMPL_247_VALUE,
    SOURCE_LOCATION_IMPL_248_VALUE, SOURCE_LOCATION_IMPL_249_VALUE, SOURCE_LOCATION_IMPL_24_VALUE,
    SOURCE_LOCATION_IMPL_250_VALUE, SOURCE_LOCATION_IMPL_251_VALUE, SOURCE_LOCATION_IMPL_252_VALUE,
    SOURCE_LOCATION_IMPL_254_VALUE, SOURCE_LOCATION_IMPL_255_VALUE, SOURCE_LOCATION_IMPL_256_VALUE,
    SOURCE_LOCATION_IMPL_257_VALUE, SOURCE_LOCATION_IMPL_258_VALUE, SOURCE_LOCATION_IMPL_261_VALUE,
    SOURCE_LOCATION_IMPL_265_VALUE, SOURCE_LOCATION_IMPL_26_VALUE, SOURCE_LOCATION_IMPL_272_VALUE,
    SOURCE_LOCATION_IMPL_273_VALUE, SOURCE_LOCATION_IMPL_274_VALUE, SOURCE_LOCATION_IMPL_277_VALUE,
    SOURCE_LOCATION_IMPL_278_VALUE, SOURCE_LOCATION_IMPL_279_VALUE, SOURCE_LOCATION_IMPL_27_VALUE,
    SOURCE_LOCATION_IMPL_280_VALUE, SOURCE_LOCATION_IMPL_287_VALUE, SOURCE_LOCATION_IMPL_288_VALUE,
    SOURCE_LOCATION_IMPL_289_VALUE, SOURCE_LOCATION_IMPL_28_VALUE, SOURCE_LOCATION_IMPL_290_VALUE,
    SOURCE_LOCATION_IMPL_291_VALUE, SOURCE_LOCATION_IMPL_292_VALUE, SOURCE_LOCATION_IMPL_295_VALUE,
    SOURCE_LOCATION_IMPL_296_VALUE, SOURCE_LOCATION_IMPL_299_VALUE, SOURCE_LOCATION_IMPL_29_VALUE,
    SOURCE_LOCATION_IMPL_300_VALUE, SOURCE_LOCATION_IMPL_302_VALUE, SOURCE_LOCATION_IMPL_305_VALUE,
    SOURCE_LOCATION_IMPL_307_VALUE, SOURCE_LOCATION_IMPL_310_VALUE, SOURCE_LOCATION_IMPL_312_VALUE,
    SOURCE_LOCATION_IMPL_316_VALUE, SOURCE_LOCATION_IMPL_318_VALUE, SOURCE_LOCATION_IMPL_324_VALUE,
    SOURCE_LOCATION_IMPL_325_VALUE, SOURCE_LOCATION_IMPL_326_VALUE, SOURCE_LOCATION_IMPL_327_VALUE,
    SOURCE_LOCATION_IMPL_328_VALUE, SOURCE_LOCATION_IMPL_329_VALUE, SOURCE_LOCATION_IMPL_32_VALUE,
    SOURCE_LOCATION_IMPL_331_VALUE, SOURCE_LOCATION_IMPL_332_VALUE, SOURCE_LOCATION_IMPL_335_VALUE,
    SOURCE_LOCATION_IMPL_339_VALUE, SOURCE_LOCATION_IMPL_340_VALUE, SOURCE_LOCATION_IMPL_342_VALUE,
    SOURCE_LOCATION_IMPL_343_VALUE, SOURCE_LOCATION_IMPL_34_VALUE, SOURCE_LOCATION_IMPL_350_VALUE,
    SOURCE_LOCATION_IMPL_351_VALUE, SOURCE_LOCATION_IMPL_354_VALUE, SOURCE_LOCATION_IMPL_356_VALUE,
    SOURCE_LOCATION_IMPL_357_VALUE, SOURCE_LOCATION_IMPL_358_VALUE, SOURCE_LOCATION_IMPL_359_VALUE,
    SOURCE_LOCATION_IMPL_364_VALUE, SOURCE_LOCATION_IMPL_368_VALUE, SOURCE_LOCATION_IMPL_369_VALUE,
    SOURCE_LOCATION_IMPL_370_VALUE, SOURCE_LOCATION_IMPL_371_VALUE, SOURCE_LOCATION_IMPL_375_VALUE,
    SOURCE_LOCATION_IMPL_377_VALUE, SOURCE_LOCATION_IMPL_378_VALUE, SOURCE_LOCATION_IMPL_379_VALUE,
    SOURCE_LOCATION_IMPL_37_VALUE, SOURCE_LOCATION_IMPL_384_VALUE, SOURCE_LOCATION_IMPL_385_VALUE,
    SOURCE_LOCATION_IMPL_387_VALUE, SOURCE_LOCATION_IMPL_388_VALUE, SOURCE_LOCATION_IMPL_389_VALUE,
    SOURCE_LOCATION_IMPL_38_VALUE, SOURCE_LOCATION_IMPL_391_VALUE, SOURCE_LOCATION_IMPL_393_VALUE,
    SOURCE_LOCATION_IMPL_394_VALUE, SOURCE_LOCATION_IMPL_395_VALUE, SOURCE_LOCATION_IMPL_396_VALUE,
    SOURCE_LOCATION_IMPL_398_VALUE, SOURCE_LOCATION_IMPL_400_VALUE, SOURCE_LOCATION_IMPL_405_VALUE,
    SOURCE_LOCATION_IMPL_406_VALUE, SOURCE_LOCATION_IMPL_407_VALUE, SOURCE_LOCATION_IMPL_408_VALUE,
    SOURCE_LOCATION_IMPL_409_VALUE, SOURCE_LOCATION_IMPL_410_VALUE, SOURCE_LOCATION_IMPL_412_VALUE,
    SOURCE_LOCATION_IMPL_413_VALUE, SOURCE_LOCATION_IMPL_415_VALUE, SOURCE_LOCATION_IMPL_417_VALUE,
    SOURCE_LOCATION_IMPL_418_VALUE, SOURCE_LOCATION_IMPL_41_VALUE, SOURCE_LOCATION_IMPL_420_VALUE,
    SOURCE_LOCATION_IMPL_423_VALUE, SOURCE_LOCATION_IMPL_424_VALUE, SOURCE_LOCATION_IMPL_425_VALUE,
    SOURCE_LOCATION_IMPL_426_VALUE, SOURCE_LOCATION_IMPL_427_VALUE, SOURCE_LOCATION_IMPL_428_VALUE,
    SOURCE_LOCATION_IMPL_429_VALUE, SOURCE_LOCATION_IMPL_42_VALUE, SOURCE_LOCATION_IMPL_431_VALUE,
    SOURCE_LOCATION_IMPL_435_VALUE, SOURCE_LOCATION_IMPL_437_VALUE, SOURCE_LOCATION_IMPL_438_VALUE,
    SOURCE_LOCATION_IMPL_440_VALUE, SOURCE_LOCATION_IMPL_443_VALUE, SOURCE_LOCATION_IMPL_444_VALUE,
    SOURCE_LOCATION_IMPL_446_VALUE, SOURCE_LOCATION_IMPL_448_VALUE, SOURCE_LOCATION_IMPL_450_VALUE,
    SOURCE_LOCATION_IMPL_451_VALUE, SOURCE_LOCATION_IMPL_452_VALUE, SOURCE_LOCATION_IMPL_454_VALUE,
    SOURCE_LOCATION_IMPL_455_VALUE, SOURCE_LOCATION_IMPL_456_VALUE, SOURCE_LOCATION_IMPL_457_VALUE,
    SOURCE_LOCATION_IMPL_458_VALUE, SOURCE_LOCATION_IMPL_459_VALUE, SOURCE_LOCATION_IMPL_462_VALUE,
    SOURCE_LOCATION_IMPL_463_VALUE, SOURCE_LOCATION_IMPL_464_VALUE, SOURCE_LOCATION_IMPL_465_VALUE,
    SOURCE_LOCATION_IMPL_466_VALUE, SOURCE_LOCATION_IMPL_469_VALUE, SOURCE_LOCATION_IMPL_473_VALUE,
    SOURCE_LOCATION_IMPL_474_VALUE, SOURCE_LOCATION_IMPL_475_VALUE, SOURCE_LOCATION_IMPL_476_VALUE,
    SOURCE_LOCATION_IMPL_477_VALUE, SOURCE_LOCATION_IMPL_479_VALUE, SOURCE_LOCATION_IMPL_47_VALUE,
    SOURCE_LOCATION_IMPL_480_VALUE, SOURCE_LOCATION_IMPL_482_VALUE, SOURCE_LOCATION_IMPL_484_VALUE,
    SOURCE_LOCATION_IMPL_485_VALUE, SOURCE_LOCATION_IMPL_486_VALUE, SOURCE_LOCATION_IMPL_488_VALUE,
    SOURCE_LOCATION_IMPL_489_VALUE, SOURCE_LOCATION_IMPL_490_VALUE, SOURCE_LOCATION_IMPL_491_VALUE,
    SOURCE_LOCATION_IMPL_492_VALUE, SOURCE_LOCATION_IMPL_493_VALUE, SOURCE_LOCATION_IMPL_496_VALUE,
    SOURCE_LOCATION_IMPL_497_VALUE, SOURCE_LOCATION_IMPL_499_VALUE, SOURCE_LOCATION_IMPL_500_VALUE,
    SOURCE_LOCATION_IMPL_502_VALUE, SOURCE_LOCATION_IMPL_503_VALUE, SOURCE_LOCATION_IMPL_505_VALUE,
    SOURCE_LOCATION_IMPL_506_VALUE, SOURCE_LOCATION_IMPL_50_VALUE, SOURCE_LOCATION_IMPL_510_VALUE,
    SOURCE_LOCATION_IMPL_511_VALUE, SOURCE_LOCATION_IMPL_514_VALUE, SOURCE_LOCATION_IMPL_516_VALUE,
    SOURCE_LOCATION_IMPL_519_VALUE, SOURCE_LOCATION_IMPL_520_VALUE, SOURCE_LOCATION_IMPL_524_VALUE,
    SOURCE_LOCATION_IMPL_525_VALUE, SOURCE_LOCATION_IMPL_526_VALUE, SOURCE_LOCATION_IMPL_529_VALUE,
    SOURCE_LOCATION_IMPL_532_VALUE, SOURCE_LOCATION_IMPL_537_VALUE, SOURCE_LOCATION_IMPL_538_VALUE,
    SOURCE_LOCATION_IMPL_540_VALUE, SOURCE_LOCATION_IMPL_541_VALUE, SOURCE_LOCATION_IMPL_543_VALUE,
    SOURCE_LOCATION_IMPL_553_VALUE, SOURCE_LOCATION_IMPL_554_VALUE, SOURCE_LOCATION_IMPL_556_VALUE,
    SOURCE_LOCATION_IMPL_558_VALUE, SOURCE_LOCATION_IMPL_559_VALUE, SOURCE_LOCATION_IMPL_560_VALUE,
    SOURCE_LOCATION_IMPL_562_VALUE, SOURCE_LOCATION_IMPL_563_VALUE, SOURCE_LOCATION_IMPL_564_VALUE,
    SOURCE_LOCATION_IMPL_565_VALUE, SOURCE_LOCATION_IMPL_568_VALUE, SOURCE_LOCATION_IMPL_569_VALUE,
    SOURCE_LOCATION_IMPL_570_VALUE, SOURCE_LOCATION_IMPL_574_VALUE, SOURCE_LOCATION_IMPL_576_VALUE,
    SOURCE_LOCATION_IMPL_579_VALUE, SOURCE_LOCATION_IMPL_57_VALUE, SOURCE_LOCATION_IMPL_583_VALUE,
    SOURCE_LOCATION_IMPL_585_VALUE, SOURCE_LOCATION_IMPL_586_VALUE, SOURCE_LOCATION_IMPL_588_VALUE,
    SOURCE_LOCATION_IMPL_589_VALUE, SOURCE_LOCATION_IMPL_58_VALUE, SOURCE_LOCATION_IMPL_594_VALUE,
    SOURCE_LOCATION_IMPL_598_VALUE, SOURCE_LOCATION_IMPL_599_VALUE, SOURCE_LOCATION_IMPL_59_VALUE,
    SOURCE_LOCATION_IMPL_601_VALUE, SOURCE_LOCATION_IMPL_603_VALUE, SOURCE_LOCATION_IMPL_605_VALUE,
    SOURCE_LOCATION_IMPL_607_VALUE, SOURCE_LOCATION_IMPL_608_VALUE, SOURCE_LOCATION_IMPL_609_VALUE,
    SOURCE_LOCATION_IMPL_611_VALUE, SOURCE_LOCATION_IMPL_613_VALUE, SOURCE_LOCATION_IMPL_616_VALUE,
    SOURCE_LOCATION_IMPL_617_VALUE, SOURCE_LOCATION_IMPL_618_VALUE, SOURCE_LOCATION_IMPL_61_VALUE,
    SOURCE_LOCATION_IMPL_620_VALUE, SOURCE_LOCATION_IMPL_621_VALUE, SOURCE_LOCATION_IMPL_62_VALUE,
    SOURCE_LOCATION_IMPL_65_VALUE, SOURCE_LOCATION_IMPL_67_VALUE, SOURCE_LOCATION_IMPL_6_VALUE,
    SOURCE_LOCATION_IMPL_71_VALUE, SOURCE_LOCATION_IMPL_72_VALUE, SOURCE_LOCATION_IMPL_73_VALUE,
    SOURCE_LOCATION_IMPL_74_VALUE, SOURCE_LOCATION_IMPL_75_VALUE, SOURCE_LOCATION_IMPL_76_VALUE,
    SOURCE_LOCATION_IMPL_77_VALUE, SOURCE_LOCATION_IMPL_78_VALUE, SOURCE_LOCATION_IMPL_81_VALUE,
    SOURCE_LOCATION_IMPL_82_VALUE, SOURCE_LOCATION_IMPL_83_VALUE, SOURCE_LOCATION_IMPL_84_VALUE,
    SOURCE_LOCATION_IMPL_86_VALUE, SOURCE_LOCATION_IMPL_88_VALUE, SOURCE_LOCATION_IMPL_89_VALUE,
    SOURCE_LOCATION_IMPL_8_VALUE, SOURCE_LOCATION_IMPL_90_VALUE, SOURCE_LOCATION_IMPL_92_VALUE,
    SOURCE_LOCATION_IMPL_94_VALUE, SOURCE_LOCATION_IMPL_95_VALUE, SOURCE_LOCATION_IMPL_96_VALUE,
    SOURCE_LOCATION_IMPL_97_VALUE, SOURCE_LOCATION_IMPL_99_VALUE, SOURCE_LOCATION_IMPL_9_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_usize_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_persistent_death_test, get_type_id_persistent_test,
};
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_eq_3,
    expect_eq_5, expect_eq_6, expect_false, expect_false_2, expect_false_3, expect_lt, expect_ne, expect_streq,
    expect_true, expect_true_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, make_and_register_test_info};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub vptr: Ptr<rt::Table>,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(G_CED_VTABLE)) } }
}

rt::forward!(GCed as New: new() -> Self = Self::new);

impl GCed {
    #[inline(always)]
    pub unsafe fn dyn_trace(&self, p1: Ptr<Visitor>) {
        ((*self.p().cast::<Ptr<GCedVtable>>()).trace)(self.p().raw(), p1.raw())
    }

    #[inline]
    pub unsafe fn trace(&self, p1: Ptr<Visitor>) {
        *TRACE_CALL_COUNT.p().m() = (*TRACE_CALL_COUNT.p()).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedVtable {
    pub trace: unsafe fn(*const GCed, *mut Visitor),
}

pub static G_CED_VTABLE: rt::Const<(rt::VTable<GCedVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

rt::derives!(GCed as GarbageCollected<GCed>);

rt::forward!(GCed as DynTrace: dyn_trace(&self, p1: Ptr<Visitor>) = Self::dyn_trace);

pub static TRACE_CALL_COUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerivedGCed {
    pub base: GCed,
}

rt::derives!(DerivedGCed, base: GCed);

impl DerivedGCed {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GCed::new() };
        this.vptr = Ptr::new(rt::table!(DERIVED_G_CED_VTABLE));
        this
    }
}

rt::forward!(DerivedGCed as New: new() -> Self = Self::new);

impl DerivedGCed {
    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>) { GCed::trace(self, v); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerivedGCedVtable {
    pub trace: unsafe fn(*const DerivedGCed, *mut Visitor),
}

pub static DERIVED_G_CED_VTABLE: rt::Const<(rt::VTable<DerivedGCedVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DerivedGCedVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

rt::forward!(DerivedGCed as Trace: trace(&self, v: Ptr<Visitor>) = Self::trace);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentRegionTraitPersistent {
    pub _empty: u8,
}

impl PersistentRegionTraitPersistent {
    #[inline]
    pub unsafe fn get(heap: Ptr<Heap>) -> Ptr<PersistentRegion> {
        heap::Heap::from_mut(heap).get_strong_persistent_region()
    }
}

rt::forward!(PersistentRegionTraitPersistent as Get<PersistentRegion>: get(heap: Ptr<Heap>) -> Ptr<PersistentRegion> = Self::get);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentRegionTraitWeakPersistent {
    pub _empty: u8,
}

impl PersistentRegionTraitWeakPersistent {
    #[inline]
    pub unsafe fn get(heap: Ptr<Heap>) -> Ptr<PersistentRegion> {
        heap::Heap::from_mut(heap).get_weak_persistent_region()
    }
}

rt::forward!(PersistentRegionTraitWeakPersistent as Get<PersistentRegion>: get(heap: Ptr<Heap>) -> Ptr<PersistentRegion> = Self::get);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentRegionTraitCrossThreadPersistent {
    pub _empty: u8,
}

impl PersistentRegionTraitCrossThreadPersistent {
    #[inline]
    pub unsafe fn get(heap: Ptr<Heap>) -> Ptr<CrossThreadPersistentRegion> {
        heap::Heap::from_mut(heap).get_strong_cross_thread_persistent_region()
    }
}

rt::forward!(PersistentRegionTraitCrossThreadPersistent as Get<CrossThreadPersistentRegion>: get(heap: Ptr<Heap>) -> Ptr<CrossThreadPersistentRegion> = Self::get);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentRegionTraitWeakCrossThreadPersistent {
    pub _empty: u8,
}

impl PersistentRegionTraitWeakCrossThreadPersistent {
    #[inline]
    pub unsafe fn get(heap: Ptr<Heap>) -> Ptr<CrossThreadPersistentRegion> {
        heap::Heap::from_mut(heap).get_weak_cross_thread_persistent_region()
    }
}

rt::forward!(PersistentRegionTraitWeakCrossThreadPersistent as Get<CrossThreadPersistentRegion>: get(heap: Ptr<Heap>) -> Ptr<CrossThreadPersistentRegion> = Self::get);

pub trait Get<T>: Sized {
    unsafe fn get(heap: Ptr<Heap>) -> Ptr<T>;
}

pub unsafe fn get_region<T: Copy, U: Copy>(heap: Ptr<Heap>) -> Ptr<T>
where
    U: Get<T>,
{
    <U as Get<T>>::get(heap)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRootVisitor {
    pub base: RootVisitorBase,
    pub weak_callbacks: VectorFn,
}

rt::derives!(TestRootVisitor, base: RootVisitorBase);

impl TestRootVisitor {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.weak_callbacks.destroy();
        RootVisitorBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitorBase::new(), weak_callbacks: VectorFn::new() };
        this.vptr = Ptr::new(rt::table!(TEST_ROOT_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn weak_callbacks(&self) -> Ptr<VectorFn> { self.weak_callbacks.p() }

    #[inline]
    pub unsafe fn process_weak_callbacks(&self) {
        let info = LivenessBrokerFactory::create();
        for cb in rt::each(self.weak_callbacks.begin_mut().__i, self.weak_callbacks.end_mut().__i) {
            rt::known(cb.first)(info.p().raw(), cb.second.raw());
        }
        self.weak_callbacks.clear();
    }

    #[inline]
    pub unsafe fn visit_root(&self, t: Ptr<rt::c_void>, desc: TraceDescriptor, p3: SourceLocation) {
        rt::known(desc.callback)(ptr::null_mut(), desc.base_object_payload.raw());
    }

    #[inline]
    pub unsafe fn visit_weak_root(
        &self,
        p1: Ptr<rt::c_void>,
        p2: TraceDescriptor,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        object: Ptr<rt::c_void>,
        p5: SourceLocation,
    ) {
        self.weak_callbacks.emplace_back_with_2_args::<Ptr<Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>>, Ptr<Ptr<rt::c_void>>, Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, _>(callback, object);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRootVisitorVtable {
    pub destroy: unsafe fn(*mut TestRootVisitor),
    pub delete: unsafe fn(*mut TestRootVisitor),
    pub visit_root: unsafe fn(*mut TestRootVisitor, *const rt::c_void, TraceDescriptor, usize),
    pub visit_weak_root: unsafe fn(
        *mut TestRootVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
        usize,
    ),
}

impl rt::Destroy for TestRootVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestRootVisitor) { TestRootVisitor::destroy(&*this) }
}

pub static TEST_ROOT_VISITOR_VTABLE: rt::Const<(rt::VTable<TestRootVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestRootVisitorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_root: |p0, p1, p2, p3| unsafe { (*p0).visit_root(Ptr::new(p1), p2, rt::same_bytes(p3)) },
        visit_weak_root: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).visit_weak_root(Ptr::new(p1), p2, p3, Ptr::new(p4), rt::same_bytes(p5))
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTest {
    pub base: TestWithHeap,
}

rt::derives!(PersistentTest, base: TestWithHeap);

impl PersistentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestVtable {
    pub destroy: unsafe fn(*mut PersistentTest),
    pub delete: unsafe fn(*mut PersistentTest),
    pub set_up: unsafe fn(*mut PersistentTest),
    pub tear_down: unsafe fn(*mut PersistentTest),
    pub test_body: unsafe fn(*mut PersistentTest),
    pub setup: unsafe fn(*mut PersistentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_VTABLE: rt::Const<(rt::VTable<PersistentTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentTestVtable {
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
pub struct PersistentDeathTest {
    pub base: TestWithHeap,
}

rt::derives!(PersistentDeathTest, base: TestWithHeap);

impl PersistentDeathTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_DEATH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentDeathTestVtable {
    pub destroy: unsafe fn(*mut PersistentDeathTest),
    pub delete: unsafe fn(*mut PersistentDeathTest),
    pub set_up: unsafe fn(*mut PersistentDeathTest),
    pub tear_down: unsafe fn(*mut PersistentDeathTest),
    pub test_body: unsafe fn(*mut PersistentDeathTest),
    pub setup: unsafe fn(*mut PersistentDeathTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_DEATH_TEST_VTABLE: rt::Const<(rt::VTable<PersistentDeathTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PersistentDeathTestVtable {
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

pub unsafe fn null_state_ctor_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        121
    );
    {
        rt::scoped!(BasicPersistent<GCed, StrongPersistentPolicy>, empty = BasicPersistent::<GCed, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_408_VALUE.p() })));
        expect_eq_6!(
            Ptr::null(),
            empty.get(),
            GCed,
            c"empty.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            124
        );
        expect_eq_6!(
            Ptr::null(),
            empty.release(),
            GCed,
            c"empty.Release()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            125
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            126
        );
    }
    {
        rt::scoped!(BasicPersistent<GCed, StrongPersistentPolicy>, empty = BasicPersistent::<GCed, StrongPersistentPolicy>::new_ptrrtcvoid(Ptr::null(), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_136_VALUE.p() })));
        expect_eq_6!(
            Ptr::null(),
            empty.get(),
            GCed,
            c"empty.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            130
        );
        expect_eq_6!(
            Ptr::null(),
            empty.release(),
            GCed,
            c"empty.Release()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            131
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            132
        );
    }
    {
        rt::scoped!(BasicPersistent<GCed, StrongPersistentPolicy>, empty = BasicPersistent::<GCed, StrongPersistentPolicy>::with_value(SENTINEL_POINTER, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_443_VALUE.p() })));
        expect_eq!(SENTINEL_POINTER_STATIC.p(), empty.p(), SentinelPointer, BasicPersistent<GCed, StrongPersistentPolicy>, c"kSentinelPointer", c"empty", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 136);
        expect_eq_5!(SENTINEL_POINTER_STATIC.p(), Ptr::to(&mut empty.release()), c"empty.Release()", 137);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            138
        );
    }
    {
        // Runtime null must not allocated associated node.
        rt::object!(
            empty = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                Ptr::null(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_316_VALUE.p() })
            )
        );
        expect_eq_6!(
            Ptr::null(),
            empty.get(),
            GCed,
            c"empty.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            143
        );
        expect_eq_6!(
            Ptr::null(),
            empty.release(),
            GCed,
            c"empty.Release()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            144
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            145
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        147
    );
}

pub unsafe fn null_state_ctor_weak_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        121
    );
    {
        rt::scoped!(BasicPersistent<GCed, WeakPersistentPolicy>, empty = BasicPersistent::<GCed, WeakPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_310_VALUE.p() })));
        expect_eq_6!(
            Ptr::null(),
            empty.get(),
            GCed,
            c"empty.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            124
        );
        expect_eq_6!(
            Ptr::null(),
            empty.release(),
            GCed,
            c"empty.Release()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            125
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            126
        );
    }
    {
        rt::scoped!(BasicPersistent<GCed, WeakPersistentPolicy>, empty = BasicPersistent::<GCed, WeakPersistentPolicy>::new_ptrrtcvoid(Ptr::null(), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_583_VALUE.p() })));
        expect_eq_6!(
            Ptr::null(),
            empty.get(),
            GCed,
            c"empty.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            130
        );
        expect_eq_6!(
            Ptr::null(),
            empty.release(),
            GCed,
            c"empty.Release()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            131
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            132
        );
    }
    {
        rt::scoped!(BasicPersistent<GCed, WeakPersistentPolicy>, empty = BasicPersistent::<GCed, WeakPersistentPolicy>::with_value(SENTINEL_POINTER, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_296_VALUE.p() })));
        expect_eq!(SENTINEL_POINTER_STATIC.p(), empty.p(), SentinelPointer, BasicPersistent<GCed, WeakPersistentPolicy>, c"kSentinelPointer", c"empty", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 136);
        expect_eq_5!(SENTINEL_POINTER_STATIC.p(), Ptr::to(&mut empty.release()), c"empty.Release()", 137);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            138
        );
    }
    {
        // Runtime null must not allocated associated node.
        rt::object!(
            empty = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                Ptr::null(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_249_VALUE.p() })
            )
        );
        expect_eq_6!(
            Ptr::null(),
            empty.get(),
            GCed,
            c"empty.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            143
        );
        expect_eq_6!(
            Ptr::null(),
            empty.release(),
            GCed,
            c"empty.Release()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            144
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            145
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        147
    );
}

pub unsafe fn null_state_ctor_cross_thread_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        121
    );
    {
        rt::scoped!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, empty = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_124_VALUE.p() })));
        expect_eq_6!(
            Ptr::null(),
            empty.get(),
            GCed,
            c"empty.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            124
        );
        expect_eq_6!(
            Ptr::null(),
            empty.release(),
            GCed,
            c"empty.Release()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            125
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            126
        );
    }
    {
        rt::scoped!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, empty = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::new_ptrrtcvoid(Ptr::null(), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_506_VALUE.p() })));
        expect_eq_6!(
            Ptr::null(),
            empty.get(),
            GCed,
            c"empty.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            130
        );
        expect_eq_6!(
            Ptr::null(),
            empty.release(),
            GCed,
            c"empty.Release()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            131
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            132
        );
    }
    {
        rt::scoped!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, empty = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::with_value(SENTINEL_POINTER, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_608_VALUE.p() })));
        expect_eq!(SENTINEL_POINTER_STATIC.p(), empty.p(), SentinelPointer, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, c"kSentinelPointer", c"empty", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 136);
        expect_eq_5!(SENTINEL_POINTER_STATIC.p(), Ptr::to(&mut empty.release()), c"empty.Release()", 137);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            138
        );
    }
    {
        // Runtime null must not allocated associated node.
        rt::object!(
            empty = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                Ptr::null(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_412_VALUE.p() })
            )
        );
        expect_eq_6!(
            Ptr::null(),
            empty.get(),
            GCed,
            c"empty.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            143
        );
        expect_eq_6!(
            Ptr::null(),
            empty.release(),
            GCed,
            c"empty.Release()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            144
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            145
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        147
    );
}

pub unsafe fn null_state_ctor_weak_cross_thread_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        121
    );
    {
        rt::scoped!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, empty = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_27_VALUE.p() })));
        expect_eq_6!(
            Ptr::null(),
            empty.get(),
            GCed,
            c"empty.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            124
        );
        expect_eq_6!(
            Ptr::null(),
            empty.release(),
            GCed,
            c"empty.Release()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            125
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            126
        );
    }
    {
        rt::scoped!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, empty = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::new_ptrrtcvoid(Ptr::null(), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_377_VALUE.p() })));
        expect_eq_6!(
            Ptr::null(),
            empty.get(),
            GCed,
            c"empty.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            130
        );
        expect_eq_6!(
            Ptr::null(),
            empty.release(),
            GCed,
            c"empty.Release()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            131
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            132
        );
    }
    {
        rt::scoped!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, empty = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::with_value(SENTINEL_POINTER, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_369_VALUE.p() })));
        expect_eq!(SENTINEL_POINTER_STATIC.p(), empty.p(), SentinelPointer, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, c"kSentinelPointer", c"empty", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 136);
        expect_eq_5!(SENTINEL_POINTER_STATIC.p(), Ptr::to(&mut empty.release()), c"empty.Release()", 137);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            138
        );
    }
    {
        // Runtime null must not allocated associated node.
        rt::object!(
            empty = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                Ptr::null(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_173_VALUE.p() })
            )
        );
        expect_eq_6!(
            Ptr::null(),
            empty.get(),
            GCed,
            c"empty.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            143
        );
        expect_eq_6!(
            Ptr::null(),
            empty.release(),
            GCed,
            c"empty.Release()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            144
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            145
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        147
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestNullStateCtorTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestNullStateCtorTest, base: PersistentTest);

impl PersistentTestNullStateCtorTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        null_state_ctor_persistent(heap);
        null_state_ctor_weak_persistent(heap);
        null_state_ctor_cross_thread_persistent(heap);
        null_state_ctor_weak_cross_thread_persistent(heap);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NullStateCtor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    150,
                ))
                .0,
            ),
            get_type_id_persistent_test(),
            SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                150,
            ),
            SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                150,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPersistentTestNullStateCtorTest>(
                    TestFactoryImpl::<PersistentTestNullStateCtorTest>::new_persistent_test_null_state_ctor_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PersistentTestNullStateCtorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_TEST_NULL_STATE_CTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestNullStateCtorTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestNullStateCtorTest),
    pub delete: unsafe fn(*mut PersistentTestNullStateCtorTest),
    pub set_up: unsafe fn(*mut PersistentTestNullStateCtorTest),
    pub tear_down: unsafe fn(*mut PersistentTestNullStateCtorTest),
    pub test_body: unsafe fn(*mut PersistentTestNullStateCtorTest),
    pub setup: unsafe fn(*mut PersistentTestNullStateCtorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_NULL_STATE_CTOR_TEST_VTABLE: rt::Const<
    (rt::VTable<PersistentTestNullStateCtorTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentTestNullStateCtorTestVtable {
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

pub unsafe fn raw_ctor_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        160
    );
    let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
    {
        rt::object!(
            p = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_396_VALUE.p() })
            )
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p.get()), c"gced", c"p.Get()", 164);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            165
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        167
    );
    {
        rt::object!(
            p = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_2(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_114_VALUE.p() })
            )
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p.get()), c"gced", c"p.Get()", 170);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            171
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        173
    );
    {
        rt::object!(
            p = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr_const(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_428_VALUE.p() })
            )
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p.get()), c"gced", c"p.Get()", 176);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            177
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        179
    );
}

pub unsafe fn raw_ctor_weak_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        160
    );
    let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
    {
        rt::object!(
            p = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_246_VALUE.p() })
            )
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p.get()), c"gced", c"p.Get()", 164);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            165
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        167
    );
    {
        rt::object!(
            p = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_2(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_378_VALUE.p() })
            )
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p.get()), c"gced", c"p.Get()", 170);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            171
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        173
    );
    {
        rt::object!(
            p = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr_const(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_89_VALUE.p() })
            )
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p.get()), c"gced", c"p.Get()", 176);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            177
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        179
    );
}

pub unsafe fn raw_ctor_cross_thread_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        160
    );
    let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
    {
        rt::object!(
            p = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_251_VALUE.p() })
            )
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p.get()), c"gced", c"p.Get()", 164);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            165
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        167
    );
    {
        rt::object!(
            p = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced_2(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_147_VALUE.p() })
            )
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p.get()), c"gced", c"p.Get()", 170);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            171
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        173
    );
    {
        rt::object!(
            p = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced_const(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_192_VALUE.p() })
            )
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p.get()), c"gced", c"p.Get()", 176);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            177
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        179
    );
}

pub unsafe fn raw_ctor_weak_cross_thread_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        160
    );
    let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
    {
        rt::object!(
            p = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_532_VALUE.p() })
            )
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p.get()), c"gced", c"p.Get()", 164);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            165
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        167
    );
    {
        rt::object!(
            p = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced_2(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_331_VALUE.p() })
            )
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p.get()), c"gced", c"p.Get()", 170);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            171
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        173
    );
    {
        rt::object!(
            p = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced_const(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_272_VALUE.p() })
            )
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p.get()), c"gced", c"p.Get()", 176);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            177
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        179
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestRawCtorTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestRawCtorTest, base: PersistentTest);

impl PersistentTestRawCtorTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        raw_ctor_persistent(heap);
        raw_ctor_weak_persistent(heap);
        raw_ctor_cross_thread_persistent(heap);
        raw_ctor_weak_cross_thread_persistent(heap);
    }
}

pub static PERSISTENT_TEST_RAW_CTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_raw_ctor_test_test_info() {
    *PERSISTENT_TEST_RAW_CTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RawCtor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    182,
                ))
                .0,
            ),
            get_type_id_persistent_test(),
            SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                182,
            ),
            SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                182,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPersistentTestRawCtorTest>(
                    TestFactoryImpl::<PersistentTestRawCtorTest>::new_persistent_test_raw_ctor_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PersistentTestRawCtorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_TEST_RAW_CTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestRawCtorTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestRawCtorTest),
    pub delete: unsafe fn(*mut PersistentTestRawCtorTest),
    pub set_up: unsafe fn(*mut PersistentTestRawCtorTest),
    pub tear_down: unsafe fn(*mut PersistentTestRawCtorTest),
    pub test_body: unsafe fn(*mut PersistentTestRawCtorTest),
    pub setup: unsafe fn(*mut PersistentTestRawCtorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_RAW_CTOR_TEST_VTABLE: rt::Const<(rt::VTable<PersistentTestRawCtorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PersistentTestRawCtorTestVtable {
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

pub unsafe fn copy_ctor_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        192
    );
    {
        rt::object!(
            p1 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_576_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            196
        );
        rt::object!(
            p2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_copy(
                p1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_554_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            198
        );
        expect_eq_3!(Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get()), c"p1.Get()", c"p2.Get()", 199);
        expect_eq_2!(p1, p2, BasicPersistent<GCed, StrongPersistentPolicy>, BasicPersistent<GCed, StrongPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 200);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        202
    );
    {
        rt::scoped!(BasicPersistent<GCed, StrongPersistentPolicy>, p1 = BasicPersistent::<GCed, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_256_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            205
        );
        rt::object!(
            p2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_copy(
                p1.p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_493_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            207
        );
        expect_eq_6!(
            Ptr::null(),
            p1.get(),
            GCed,
            c"p1.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            208
        );
        expect_eq_2!(p1.p(), p2, BasicPersistent<GCed, StrongPersistentPolicy>, BasicPersistent<GCed, StrongPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 209);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        211
    );
    {
        rt::object!(
            p1 = BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_34_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            215
        );
        rt::object!(BasicPersistent<GCed, StrongPersistentPolicy>, p2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_with_other::<DerivedGCed, StrongPersistentPolicy>(p1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_288_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            217
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"p1.Get()".p(), c"p2.Get()".p(), Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        218,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(p1, p2, BasicPersistent<DerivedGCed, StrongPersistentPolicy>, BasicPersistent<GCed, StrongPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 219);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        221
    );
    {
        rt::object!(
            prototype = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_67_VALUE.p() })
            )
        );
        rt::scoped!(
            VectorGCedBasicPersistentGCedStrongPersistentPolicy,
            vector = VectorGCedBasicPersistentGCedStrongPersistentPolicy::new()
        );
        vector.reserve_4(COPY_CTOR_SLOTS);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            228
        );
        for i in 0..COPY_CTOR_SLOTS {
            vector.emplace_back_with_arg_5(prototype);
            expect_eq_2!(
                Ptr::to(&mut (i + 2)),
                Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
                usize,
                usize,
                c"i + 2",
                c"GetRegion<PersistentType>(heap).NodesInUse()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                231
            );
        }
        vector.clear_2();
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            234
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        236
    );
}

pub unsafe fn copy_ctor_weak_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        192
    );
    {
        rt::object!(
            p1 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_291_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            196
        );
        rt::object!(
            p2 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_copy(
                p1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_151_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            198
        );
        expect_eq_3!(Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get()), c"p1.Get()", c"p2.Get()", 199);
        expect_eq_2!(p1, p2, BasicPersistent<GCed, WeakPersistentPolicy>, BasicPersistent<GCed, WeakPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 200);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        202
    );
    {
        rt::scoped!(BasicPersistent<GCed, WeakPersistentPolicy>, p1 = BasicPersistent::<GCed, WeakPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_128_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            205
        );
        rt::object!(
            p2 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_copy(
                p1.p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_326_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            207
        );
        expect_eq_6!(
            Ptr::null(),
            p1.get(),
            GCed,
            c"p1.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            208
        );
        expect_eq_2!(p1.p(), p2, BasicPersistent<GCed, WeakPersistentPolicy>, BasicPersistent<GCed, WeakPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 209);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        211
    );
    {
        rt::object!(
            p1 = BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_50_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            215
        );
        rt::object!(BasicPersistent<GCed, WeakPersistentPolicy>, p2 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_with_other::<DerivedGCed, WeakPersistentPolicy>(p1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_265_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            217
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"p1.Get()".p(), c"p2.Get()".p(), Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        218,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(p1, p2, BasicPersistent<DerivedGCed, WeakPersistentPolicy>, BasicPersistent<GCed, WeakPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 219);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        221
    );
    {
        rt::object!(
            prototype = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_65_VALUE.p() })
            )
        );
        rt::scoped!(
            VectorGCedBasicPersistentGCedWeakPersistentPolicy,
            vector = VectorGCedBasicPersistentGCedWeakPersistentPolicy::new()
        );
        vector.reserve_4(COPY_CTOR_SLOTS);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            228
        );
        for i in 0..COPY_CTOR_SLOTS {
            vector.emplace_back_with_arg_5(prototype);
            expect_eq_2!(
                Ptr::to(&mut (i + 2)),
                Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
                usize,
                usize,
                c"i + 2",
                c"GetRegion<PersistentType>(heap).NodesInUse()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                231
            );
        }
        vector.clear_2();
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            234
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        236
    );
}

pub unsafe fn copy_ctor_cross_thread_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        192
    );
    {
        rt::object!(
            p1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_335_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            196
        );
        rt::object!(
            p2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_copy(
                p1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_200_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            198
        );
        expect_eq_3!(Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get()), c"p1.Get()", c"p2.Get()", 199);
        expect_eq_2!(p1, p2, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 200);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        202
    );
    {
        rt::scoped!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, p1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_370_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            205
        );
        rt::object!(
            p2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_copy(
                p1.p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_520_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            207
        );
        expect_eq_6!(
            Ptr::null(),
            p1.get(),
            GCed,
            c"p1.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            208
        );
        expect_eq_2!(p1.p(), p2, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 209);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        211
    );
    {
        rt::object!(
            p1 = BasicCrossThreadPersistent::<DerivedGCed, StrongCrossThreadPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_444_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            215
        );
        rt::object!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, p2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_with_other::<DerivedGCed, StrongCrossThreadPersistentPolicy>(p1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_379_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            217
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"p1.Get()".p(), c"p2.Get()".p(), Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        218,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(p1, p2, BasicCrossThreadPersistent<DerivedGCed, StrongCrossThreadPersistentPolicy>, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 219);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        221
    );
    {
        rt::object!(
            prototype = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_357_VALUE.p() })
            )
        );
        rt::scoped!(
            VectorGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy,
            vector = VectorGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy::new()
        );
        vector.reserve_4(COPY_CTOR_SLOTS);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            228
        );
        for i in 0..COPY_CTOR_SLOTS {
            vector.emplace_back_with_arg_5(prototype);
            expect_eq_2!(
                Ptr::to(&mut (i + 2)),
                Ptr::to(
                    &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                        .nodes_in_use()
                ),
                usize,
                usize,
                c"i + 2",
                c"GetRegion<PersistentType>(heap).NodesInUse()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                231
            );
        }
        vector.clear_2();
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            234
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        236
    );
}

pub unsafe fn copy_ctor_weak_cross_thread_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        192
    );
    {
        rt::object!(
            p1 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_81_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            196
        );
        rt::object!(
            p2 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_copy(
                p1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_274_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            198
        );
        expect_eq_3!(Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get()), c"p1.Get()", c"p2.Get()", 199);
        expect_eq_2!(p1, p2, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 200);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        202
    );
    {
        rt::scoped!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, p1 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_42_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            205
        );
        rt::object!(
            p2 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_copy(
                p1.p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_464_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            207
        );
        expect_eq_6!(
            Ptr::null(),
            p1.get(),
            GCed,
            c"p1.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            208
        );
        expect_eq_2!(p1.p(), p2, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 209);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        211
    );
    {
        rt::object!(
            p1 = BasicCrossThreadPersistent::<DerivedGCed, WeakCrossThreadPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_206_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            215
        );
        rt::object!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, p2 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_with_other::<DerivedGCed, WeakCrossThreadPersistentPolicy>(p1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_452_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            217
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"p1.Get()".p(), c"p2.Get()".p(), Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        218,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(p1, p2, BasicCrossThreadPersistent<DerivedGCed, WeakCrossThreadPersistentPolicy>, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 219);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        221
    );
    {
        rt::object!(
            prototype = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_446_VALUE.p() })
            )
        );
        rt::scoped!(
            VectorGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy,
            vector = VectorGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy::new()
        );
        vector.reserve_4(COPY_CTOR_SLOTS);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            228
        );
        for i in 0..COPY_CTOR_SLOTS {
            vector.emplace_back_with_arg_5(prototype);
            expect_eq_2!(
                Ptr::to(&mut (i + 2)),
                Ptr::to(
                    &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(
                        heap
                    )
                    .nodes_in_use()
                ),
                usize,
                usize,
                c"i + 2",
                c"GetRegion<PersistentType>(heap).NodesInUse()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                231
            );
        }
        vector.clear_2();
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            234
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        236
    );
}

pub const COPY_CTOR_SLOTS: usize = 512;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestCopyCtorTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestCopyCtorTest, base: PersistentTest);

impl PersistentTestCopyCtorTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        copy_ctor_persistent(heap);
        copy_ctor_weak_persistent(heap);
        copy_ctor_cross_thread_persistent(heap);
        copy_ctor_weak_cross_thread_persistent(heap);
    }
}

pub static PERSISTENT_TEST_COPY_CTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_copy_ctor_test_test_info() {
    *PERSISTENT_TEST_COPY_CTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CopyCtor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    239,
                ))
                .0,
            ),
            get_type_id_persistent_test(),
            SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                239,
            ),
            SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                239,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPersistentTestCopyCtorTest>(
                    TestFactoryImpl::<PersistentTestCopyCtorTest>::new_persistent_test_copy_ctor_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PersistentTestCopyCtorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_TEST_COPY_CTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestCopyCtorTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestCopyCtorTest),
    pub delete: unsafe fn(*mut PersistentTestCopyCtorTest),
    pub set_up: unsafe fn(*mut PersistentTestCopyCtorTest),
    pub tear_down: unsafe fn(*mut PersistentTestCopyCtorTest),
    pub test_body: unsafe fn(*mut PersistentTestCopyCtorTest),
    pub setup: unsafe fn(*mut PersistentTestCopyCtorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_COPY_CTOR_TEST_VTABLE: rt::Const<(rt::VTable<PersistentTestCopyCtorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PersistentTestCopyCtorTestVtable {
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

pub unsafe fn move_ctor_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        249
    );
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            p1 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_17_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            253
        );
        rt::object!(p2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_move(p1));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            255
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p2.get()), c"gced", c"p2.Get()", 256);
        // Moved-from-object is in the valid specified (nullptr) state.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"p1.Get()".p(), Ptr::null(), p1.get()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                    258,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        260
    );
    {
        rt::object!(
            p1 = BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_15_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            264
        );
        // Move ctor is not heterogeneous - fall back to copy ctor.
        rt::object!(BasicPersistent<GCed, StrongPersistentPolicy>, p2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_with_other::<DerivedGCed, StrongPersistentPolicy>(p1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_152_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            267
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"p1.Get()".p(), c"p2.Get()".p(), Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        268,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(p1, p2, BasicPersistent<DerivedGCed, StrongPersistentPolicy>, BasicPersistent<GCed, StrongPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 269);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        271
    );
    {
        rt::scoped!(BasicPersistent<GCed, StrongPersistentPolicy>, p1 = BasicPersistent::<GCed, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_429_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            274
        );
        rt::object!(p2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_move(p1.p()));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            276
        );
        expect_eq_6!(
            Ptr::null(),
            p1.get(),
            GCed,
            c"p1.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            277
        );
        expect_eq_2!(p1.p(), p2, BasicPersistent<GCed, StrongPersistentPolicy>, BasicPersistent<GCed, StrongPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 278);
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        280
    );
}

pub unsafe fn move_ctor_weak_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        249
    );
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            p1 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_569_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            253
        );
        rt::object!(p2 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_move(p1));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            255
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p2.get()), c"gced", c"p2.Get()", 256);
        // Moved-from-object is in the valid specified (nullptr) state.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"p1.Get()".p(), Ptr::null(), p1.get()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                    258,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        260
    );
    {
        rt::object!(
            p1 = BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_603_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            264
        );
        // Move ctor is not heterogeneous - fall back to copy ctor.
        rt::object!(BasicPersistent<GCed, WeakPersistentPolicy>, p2 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_with_other::<DerivedGCed, WeakPersistentPolicy>(p1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_72_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            267
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"p1.Get()".p(), c"p2.Get()".p(), Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        268,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(p1, p2, BasicPersistent<DerivedGCed, WeakPersistentPolicy>, BasicPersistent<GCed, WeakPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 269);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        271
    );
    {
        rt::scoped!(BasicPersistent<GCed, WeakPersistentPolicy>, p1 = BasicPersistent::<GCed, WeakPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_393_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            274
        );
        rt::object!(p2 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_move(p1.p()));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            276
        );
        expect_eq_6!(
            Ptr::null(),
            p1.get(),
            GCed,
            c"p1.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            277
        );
        expect_eq_2!(p1.p(), p2, BasicPersistent<GCed, WeakPersistentPolicy>, BasicPersistent<GCed, WeakPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 278);
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        280
    );
}

pub unsafe fn move_ctor_cross_thread_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        249
    );
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            p1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_415_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            253
        );
        rt::object!(p2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_move(p1));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            255
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p2.get()), c"gced", c"p2.Get()", 256);
        // Moved-from-object is in the valid specified (nullptr) state.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"p1.Get()".p(), Ptr::null(), p1.get()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                    258,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        260
    );
    {
        rt::object!(
            p1 = BasicCrossThreadPersistent::<DerivedGCed, StrongCrossThreadPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_431_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            264
        );
        // Move ctor is not heterogeneous - fall back to copy ctor.
        rt::object!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, p2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_with_other::<DerivedGCed, StrongCrossThreadPersistentPolicy>(p1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_22_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            267
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"p1.Get()".p(), c"p2.Get()".p(), Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        268,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(p1, p2, BasicCrossThreadPersistent<DerivedGCed, StrongCrossThreadPersistentPolicy>, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 269);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        271
    );
    {
        rt::scoped!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, p1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_102_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            274
        );
        rt::object!(p2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_move(p1.p()));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            276
        );
        expect_eq_6!(
            Ptr::null(),
            p1.get(),
            GCed,
            c"p1.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            277
        );
        expect_eq_2!(p1.p(), p2, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 278);
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        280
    );
}

pub unsafe fn move_ctor_weak_cross_thread_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        249
    );
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            p1 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_223_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            253
        );
        rt::object!(p2 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_move(p1));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            255
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p2.get()), c"gced", c"p2.Get()", 256);
        // Moved-from-object is in the valid specified (nullptr) state.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"p1.Get()".p(), Ptr::null(), p1.get()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                    258,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        260
    );
    {
        rt::object!(
            p1 = BasicCrossThreadPersistent::<DerivedGCed, WeakCrossThreadPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_76_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            264
        );
        // Move ctor is not heterogeneous - fall back to copy ctor.
        rt::object!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, p2 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_with_other::<DerivedGCed, WeakCrossThreadPersistentPolicy>(p1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_292_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            267
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"p1.Get()".p(), c"p2.Get()".p(), Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        268,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(p1, p2, BasicCrossThreadPersistent<DerivedGCed, WeakCrossThreadPersistentPolicy>, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 269);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        271
    );
    {
        rt::scoped!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, p1 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_409_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            274
        );
        rt::object!(p2 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_move(p1.p()));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            276
        );
        expect_eq_6!(
            Ptr::null(),
            p1.get(),
            GCed,
            c"p1.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            277
        );
        expect_eq_2!(p1.p(), p2, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 278);
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        280
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestMoveCtorTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestMoveCtorTest, base: PersistentTest);

impl PersistentTestMoveCtorTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        move_ctor_persistent(heap);
        move_ctor_weak_persistent(heap);
        move_ctor_cross_thread_persistent(heap);
        move_ctor_weak_cross_thread_persistent(heap);
    }
}

pub static PERSISTENT_TEST_MOVE_CTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_move_ctor_test_test_info() {
    *PERSISTENT_TEST_MOVE_CTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MoveCtor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    283,
                ))
                .0,
            ),
            get_type_id_persistent_test(),
            SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                283,
            ),
            SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                283,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPersistentTestMoveCtorTest>(
                    TestFactoryImpl::<PersistentTestMoveCtorTest>::new_persistent_test_move_ctor_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PersistentTestMoveCtorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_TEST_MOVE_CTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestMoveCtorTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestMoveCtorTest),
    pub delete: unsafe fn(*mut PersistentTestMoveCtorTest),
    pub set_up: unsafe fn(*mut PersistentTestMoveCtorTest),
    pub tear_down: unsafe fn(*mut PersistentTestMoveCtorTest),
    pub test_body: unsafe fn(*mut PersistentTestMoveCtorTest),
    pub setup: unsafe fn(*mut PersistentTestMoveCtorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_MOVE_CTOR_TEST_VTABLE: rt::Const<(rt::VTable<PersistentTestMoveCtorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PersistentTestMoveCtorTestVtable {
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

pub unsafe fn member_ctor_persistent_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        294
    );
    {
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, m = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::object!(BasicPersistent<GCed, StrongPersistentPolicy>, p = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_with_member::<StrongMemberTag, DijkstraWriteBarrierPolicy>(m, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_258_VALUE.p() })));
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 299);
        expect_eq!(m, p, BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, BasicPersistent<GCed, StrongPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 300);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            301
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        303
    );
}

pub unsafe fn member_ctor_persistent_untraced_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        294
    );
    {
        rt::local!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, m = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::object!(BasicPersistent<GCed, StrongPersistentPolicy>, p = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_with_member::<UntracedMemberTag, NoWriteBarrierPolicy>(m, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_222_VALUE.p() })));
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 299);
        expect_eq!(m, p, BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, BasicPersistent<GCed, StrongPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 300);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            301
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        303
    );
}

pub unsafe fn member_ctor_persistent_weak_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        294
    );
    {
        rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, m = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::object!(BasicPersistent<GCed, StrongPersistentPolicy>, p = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_with_member::<WeakMemberTag, DijkstraWriteBarrierPolicy>(m, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_435_VALUE.p() })));
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 299);
        expect_eq!(m, p, BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, BasicPersistent<GCed, StrongPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 300);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            301
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        303
    );
}

pub unsafe fn member_ctor_weak_persistent_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        294
    );
    {
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, m = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::object!(BasicPersistent<GCed, WeakPersistentPolicy>, p = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_with_member::<StrongMemberTag, DijkstraWriteBarrierPolicy>(m, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_480_VALUE.p() })));
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 299);
        expect_eq!(m, p, BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, BasicPersistent<GCed, WeakPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 300);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            301
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        303
    );
}

pub unsafe fn member_ctor_weak_persistent_untraced_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        294
    );
    {
        rt::local!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, m = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::object!(BasicPersistent<GCed, WeakPersistentPolicy>, p = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_with_member::<UntracedMemberTag, NoWriteBarrierPolicy>(m, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_229_VALUE.p() })));
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 299);
        expect_eq!(m, p, BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, BasicPersistent<GCed, WeakPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 300);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            301
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        303
    );
}

pub unsafe fn member_ctor_weak_persistent_weak_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        294
    );
    {
        rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, m = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::object!(BasicPersistent<GCed, WeakPersistentPolicy>, p = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_with_member::<WeakMemberTag, DijkstraWriteBarrierPolicy>(m, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_356_VALUE.p() })));
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 299);
        expect_eq!(m, p, BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, BasicPersistent<GCed, WeakPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 300);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            301
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        303
    );
}

pub unsafe fn member_ctor_cross_thread_persistent_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        294
    );
    {
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, m = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::object!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, p = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_with_member::<StrongMemberTag, DijkstraWriteBarrierPolicy>({
            rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, v = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct_copy(m));
            *v
        }, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_32_VALUE.p() })));
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 299);
        expect_eq!(m, p, BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 300);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            301
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        303
    );
}

pub unsafe fn member_ctor_cross_thread_persistent_untraced_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        294
    );
    {
        rt::local!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, m = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::object!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, p = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_with_member::<UntracedMemberTag, NoWriteBarrierPolicy>({
            rt::local!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, v = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::construct_copy(m));
            *v
        }, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_59_VALUE.p() })));
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 299);
        expect_eq!(m, p, BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 300);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            301
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        303
    );
}

pub unsafe fn member_ctor_cross_thread_persistent_weak_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        294
    );
    {
        rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, m = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::object!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, p = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_with_member::<WeakMemberTag, DijkstraWriteBarrierPolicy>({
            rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, v = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct_copy(m));
            *v
        }, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_359_VALUE.p() })));
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 299);
        expect_eq!(m, p, BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 300);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            301
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        303
    );
}

pub unsafe fn member_ctor_weak_cross_thread_persistent_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        294
    );
    {
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, m = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::object!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, p = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_with_member::<StrongMemberTag, DijkstraWriteBarrierPolicy>({
            rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, v = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct_copy(m));
            *v
        }, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_110_VALUE.p() })));
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 299);
        expect_eq!(m, p, BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 300);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            301
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        303
    );
}

pub unsafe fn member_ctor_weak_cross_thread_persistent_untraced_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        294
    );
    {
        rt::local!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, m = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::object!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, p = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_with_member::<UntracedMemberTag, NoWriteBarrierPolicy>({
            rt::local!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, v = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::construct_copy(m));
            *v
        }, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_19_VALUE.p() })));
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 299);
        expect_eq!(m, p, BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 300);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            301
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        303
    );
}

pub unsafe fn member_ctor_weak_cross_thread_persistent_weak_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        294
    );
    {
        rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, m = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::object!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, p = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_with_member::<WeakMemberTag, DijkstraWriteBarrierPolicy>({
            rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, v = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct_copy(m));
            *v
        }, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_29_VALUE.p() })));
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 299);
        expect_eq!(m, p, BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 300);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            301
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        303
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestMemberCtorTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestMemberCtorTest, base: PersistentTest);

impl PersistentTestMemberCtorTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        member_ctor_persistent_member(heap);
        member_ctor_persistent_weak_member(heap);
        member_ctor_persistent_untraced_member(heap);
        member_ctor_weak_persistent_member(heap);
        member_ctor_weak_persistent_weak_member(heap);
        member_ctor_weak_persistent_untraced_member(heap);
        member_ctor_cross_thread_persistent_member(heap);
        member_ctor_cross_thread_persistent_weak_member(heap);
        member_ctor_cross_thread_persistent_untraced_member(heap);
        member_ctor_weak_cross_thread_persistent_member(heap);
        member_ctor_weak_cross_thread_persistent_weak_member(heap);
        member_ctor_weak_cross_thread_persistent_untraced_member(heap);
    }
}

pub static PERSISTENT_TEST_MEMBER_CTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_member_ctor_test_test_info() {
    *PERSISTENT_TEST_MEMBER_CTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MemberCtor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    306,
                ))
                .0,
            ),
            get_type_id_persistent_test(),
            SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                306,
            ),
            SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                306,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPersistentTestMemberCtorTest>(
                    TestFactoryImpl::<PersistentTestMemberCtorTest>::new_persistent_test_member_ctor_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PersistentTestMemberCtorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_TEST_MEMBER_CTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestMemberCtorTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestMemberCtorTest),
    pub delete: unsafe fn(*mut PersistentTestMemberCtorTest),
    pub set_up: unsafe fn(*mut PersistentTestMemberCtorTest),
    pub tear_down: unsafe fn(*mut PersistentTestMemberCtorTest),
    pub test_body: unsafe fn(*mut PersistentTestMemberCtorTest),
    pub setup: unsafe fn(*mut PersistentTestMemberCtorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_MEMBER_CTOR_TEST_VTABLE: rt::Const<(rt::VTable<PersistentTestMemberCtorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PersistentTestMemberCtorTestVtable {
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

pub unsafe fn null_state_assignment_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        324
    );
    {
        rt::object!(
            p = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_129_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            328
        );
        p.assign_ptrrtcvoid(Ptr::null());
        expect_eq_6!(
            Ptr::null(),
            p.get(),
            GCed,
            c"p.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            330
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            331
        );
    }
    {
        rt::object!(
            p = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_466_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            336
        );
        p.assign_sentinel_pointer(SENTINEL_POINTER);
        expect_eq!(SENTINEL_POINTER_STATIC.p(), p, SentinelPointer, BasicPersistent<GCed, StrongPersistentPolicy>, c"kSentinelPointer", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 338);
        expect_eq_5!(SENTINEL_POINTER_STATIC.p(), Ptr::to(&mut p.get()), c"p.Get()", 339);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            340
        );
    }
    rt::object!(
        p = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_451_VALUE.p() })
        )
    );
    expect_eq!(
        Ptr::to(&mut 1),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"1u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        345
    );
    p.assign_2(Ptr::null());
    expect_eq_6!(
        Ptr::null(),
        p.get(),
        GCed,
        c"p.Get()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        347
    );
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        348
    );
}

pub unsafe fn null_state_assignment_weak_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        324
    );
    {
        rt::object!(
            p = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_410_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            328
        );
        p.assign_ptrrtcvoid(Ptr::null());
        expect_eq_6!(
            Ptr::null(),
            p.get(),
            GCed,
            c"p.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            330
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            331
        );
    }
    {
        rt::object!(
            p = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_437_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            336
        );
        p.assign_sentinel_pointer(SENTINEL_POINTER);
        expect_eq!(SENTINEL_POINTER_STATIC.p(), p, SentinelPointer, BasicPersistent<GCed, WeakPersistentPolicy>, c"kSentinelPointer", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 338);
        expect_eq_5!(SENTINEL_POINTER_STATIC.p(), Ptr::to(&mut p.get()), c"p.Get()", 339);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            340
        );
    }
    rt::object!(
        p = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_425_VALUE.p() })
        )
    );
    expect_eq!(
        Ptr::to(&mut 1),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"1u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        345
    );
    p.assign_2(Ptr::null());
    expect_eq_6!(
        Ptr::null(),
        p.get(),
        GCed,
        c"p.Get()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        347
    );
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        348
    );
}

pub unsafe fn null_state_assignment_cross_thread_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        324
    );
    {
        rt::object!(
            p = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_475_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            328
        );
        p.assign_ptrrtcvoid(Ptr::null());
        expect_eq_6!(
            Ptr::null(),
            p.get(),
            GCed,
            c"p.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            330
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            331
        );
    }
    {
        rt::object!(
            p = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_594_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            336
        );
        p.assign_sentinel_pointer(SENTINEL_POINTER);
        expect_eq!(SENTINEL_POINTER_STATIC.p(), p, SentinelPointer, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, c"kSentinelPointer", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 338);
        expect_eq_5!(SENTINEL_POINTER_STATIC.p(), Ptr::to(&mut p.get()), c"p.Get()", 339);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            340
        );
    }
    rt::object!(
        p = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_99_VALUE.p() })
        )
    );
    expect_eq!(
        Ptr::to(&mut 1),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"1u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        345
    );
    p.assign_ptr(Ptr::null());
    expect_eq_6!(
        Ptr::null(),
        p.get(),
        GCed,
        c"p.Get()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        347
    );
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        348
    );
}

pub unsafe fn null_state_assignment_weak_cross_thread_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        324
    );
    {
        rt::object!(
            p = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_169_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            328
        );
        p.assign_ptrrtcvoid(Ptr::null());
        expect_eq_6!(
            Ptr::null(),
            p.get(),
            GCed,
            c"p.Get()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            330
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            331
        );
    }
    {
        rt::object!(
            p = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_505_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            336
        );
        p.assign_sentinel_pointer(SENTINEL_POINTER);
        expect_eq!(SENTINEL_POINTER_STATIC.p(), p, SentinelPointer, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, c"kSentinelPointer", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 338);
        expect_eq_5!(SENTINEL_POINTER_STATIC.p(), Ptr::to(&mut p.get()), c"p.Get()", 339);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            340
        );
    }
    rt::object!(
        p = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_558_VALUE.p() })
        )
    );
    expect_eq!(
        Ptr::to(&mut 1),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"1u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        345
    );
    p.assign_ptr(Ptr::null());
    expect_eq_6!(
        Ptr::null(),
        p.get(),
        GCed,
        c"p.Get()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        347
    );
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        348
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestNullStateAssignmentTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestNullStateAssignmentTest, base: PersistentTest);

impl PersistentTestNullStateAssignmentTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        null_state_assignment_persistent(heap);
        null_state_assignment_weak_persistent(heap);
        null_state_assignment_cross_thread_persistent(heap);
        null_state_assignment_weak_cross_thread_persistent(heap);
    }
}

pub static PERSISTENT_TEST_NULL_STATE_ASSIGNMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_null_state_assignment_test_test_info() {
    *PERSISTENT_TEST_NULL_STATE_ASSIGNMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0), c"NullStateAssignment".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 352)).0), get_type_id_persistent_test(), SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), 352), SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), 352), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPersistentTestNullStateAssignmentTest>(TestFactoryImpl::<PersistentTestNullStateAssignmentTest>::new_persistent_test_null_state_assignment_test())).0).release().cast())
    };
}

impl PersistentTestNullStateAssignmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PERSISTENT_TEST_NULL_STATE_ASSIGNMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestNullStateAssignmentTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestNullStateAssignmentTest),
    pub delete: unsafe fn(*mut PersistentTestNullStateAssignmentTest),
    pub set_up: unsafe fn(*mut PersistentTestNullStateAssignmentTest),
    pub tear_down: unsafe fn(*mut PersistentTestNullStateAssignmentTest),
    pub test_body: unsafe fn(*mut PersistentTestNullStateAssignmentTest),
    pub setup: unsafe fn(*mut PersistentTestNullStateAssignmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_NULL_STATE_ASSIGNMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentTestNullStateAssignmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentTestNullStateAssignmentTestVtable {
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

pub unsafe fn raw_assignment_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        362
    );
    let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
    {
        rt::scoped!(BasicPersistent<GCed, StrongPersistentPolicy>, p = BasicPersistent::<GCed, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_290_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            366
        );
        p.assign_2(gced);
        expect_eq_3!(gced.p(), Ptr::to(&mut p.get()), c"gced", c"p.Get()", 368);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            369
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        371
    );
    {
        rt::scoped!(BasicPersistent<GCed, StrongPersistentPolicy>, p = BasicPersistent::<GCed, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_375_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            374
        );
        {
            rt::object!(
                t = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_2(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_538_VALUE.p() })
                )
            );
            p.assign_move(t);
        }
        expect_eq_3!(gced.p(), Ptr::to(&mut p.get()), c"gced", c"p.Get()", 376);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            377
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        379
    );
}

pub unsafe fn raw_assignment_weak_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        362
    );
    let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
    {
        rt::scoped!(BasicPersistent<GCed, WeakPersistentPolicy>, p = BasicPersistent::<GCed, WeakPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_540_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            366
        );
        p.assign_2(gced);
        expect_eq_3!(gced.p(), Ptr::to(&mut p.get()), c"gced", c"p.Get()", 368);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            369
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        371
    );
    {
        rt::scoped!(BasicPersistent<GCed, WeakPersistentPolicy>, p = BasicPersistent::<GCed, WeakPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_491_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            374
        );
        {
            rt::object!(
                t = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_2(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_208_VALUE.p() })
                )
            );
            p.assign_move(t);
        }
        expect_eq_3!(gced.p(), Ptr::to(&mut p.get()), c"gced", c"p.Get()", 376);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            377
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        379
    );
}

pub unsafe fn raw_assignment_cross_thread_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        362
    );
    let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
    {
        rt::scoped!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, p = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_185_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            366
        );
        p.assign_ptr(gced);
        expect_eq_3!(gced.p(), Ptr::to(&mut p.get()), c"gced", c"p.Get()", 368);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            369
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        371
    );
    {
        rt::scoped!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, p = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_38_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            374
        );
        {
            rt::object!(
                t = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced_2(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_254_VALUE.p() })
                )
            );
            p.assign_move(t);
        }
        expect_eq_3!(gced.p(), Ptr::to(&mut p.get()), c"gced", c"p.Get()", 376);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            377
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        379
    );
}

pub unsafe fn raw_assignment_weak_cross_thread_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        362
    );
    let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
    {
        rt::scoped!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, p = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_613_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            366
        );
        p.assign_ptr(gced);
        expect_eq_3!(gced.p(), Ptr::to(&mut p.get()), c"gced", c"p.Get()", 368);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            369
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        371
    );
    {
        rt::scoped!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, p = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_324_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            374
        );
        {
            rt::object!(
                t = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced_2(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_388_VALUE.p() })
                )
            );
            p.assign_move(t);
        }
        expect_eq_3!(gced.p(), Ptr::to(&mut p.get()), c"gced", c"p.Get()", 376);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            377
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        379
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestRawAssignmentTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestRawAssignmentTest, base: PersistentTest);

impl PersistentTestRawAssignmentTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        raw_assignment_persistent(heap);
        raw_assignment_weak_persistent(heap);
        raw_assignment_cross_thread_persistent(heap);
        raw_assignment_weak_cross_thread_persistent(heap);
    }
}

pub static PERSISTENT_TEST_RAW_ASSIGNMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_raw_assignment_test_test_info() {
    *PERSISTENT_TEST_RAW_ASSIGNMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RawAssignment".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    382,
                ))
                .0,
            ),
            get_type_id_persistent_test(),
            SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                382,
            ),
            SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                382,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPersistentTestRawAssignmentTest>(
                    TestFactoryImpl::<PersistentTestRawAssignmentTest>::new_persistent_test_raw_assignment_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PersistentTestRawAssignmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_TEST_RAW_ASSIGNMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestRawAssignmentTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestRawAssignmentTest),
    pub delete: unsafe fn(*mut PersistentTestRawAssignmentTest),
    pub set_up: unsafe fn(*mut PersistentTestRawAssignmentTest),
    pub tear_down: unsafe fn(*mut PersistentTestRawAssignmentTest),
    pub test_body: unsafe fn(*mut PersistentTestRawAssignmentTest),
    pub setup: unsafe fn(*mut PersistentTestRawAssignmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_RAW_ASSIGNMENT_TEST_VTABLE: rt::Const<(rt::VTable<PersistentTestRawAssignmentTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PersistentTestRawAssignmentTestVtable {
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

pub unsafe fn copy_assignment_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        392
    );
    {
        rt::object!(
            p1 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_564_VALUE.p() })
            )
        );
        rt::scoped!(BasicPersistent<GCed, StrongPersistentPolicy>, p2 = BasicPersistent::<GCed, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_476_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            397
        );
        p2.assign_basic_persistent(p1);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            399
        );
        expect_eq_3!(Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get()), c"p1.Get()", c"p2.Get()", 400);
        expect_eq_2!(p1, p2.p(), BasicPersistent<GCed, StrongPersistentPolicy>, BasicPersistent<GCed, StrongPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 401);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        403
    );
    {
        rt::object!(
            p1 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_71_VALUE.p() })
            )
        );
        rt::object!(
            p2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_139_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            409
        );
        p2.assign_basic_persistent(p1);
        // The old node from p2 must be dropped.
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            412
        );
        expect_eq_3!(Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get()), c"p1.Get()", c"p2.Get()", 413);
        expect_eq_2!(p1, p2, BasicPersistent<GCed, StrongPersistentPolicy>, BasicPersistent<GCed, StrongPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 414);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        416
    );
    {
        rt::object!(
            p1 = BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_41_VALUE.p() })
            )
        );
        rt::scoped!(BasicPersistent<GCed, StrongPersistentPolicy>, p2 = BasicPersistent::<GCed, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_519_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            421
        );
        p2.assign_basic_persistent_keep_location_policy(p1);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            423
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"p1.Get()".p(), c"p2.Get()".p(), Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        424,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(p1, p2.p(), BasicPersistent<DerivedGCed, StrongPersistentPolicy>, BasicPersistent<GCed, StrongPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 425);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        427
    );
    {
        rt::object!(
            prototype = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_135_VALUE.p() })
            )
        );
        rt::scoped!(
            VectorGCedBasicPersistentGCedStrongPersistentPolicy,
            vector = VectorGCedBasicPersistentGCedStrongPersistentPolicy::with_n(COPY_ASSIGNMENT_SLOTS)
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            433
        );
        let mut i: usize = 0;
        for p in rt::each(vector.begin_mut().__i, vector.end_mut().__i) {
            p.assign_basic_persistent(prototype);
            expect_eq!(
                Ptr::to(&mut i.wrapping_add(2)),
                Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
                usize,
                usize,
                c"i + 2",
                c"GetRegion<PersistentType>(heap).NodesInUse()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                437
            );
            i = i.wrapping_add(1);
        }
        vector.clear_2();
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            441
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        443
    );
}

pub unsafe fn copy_assignment_weak_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        392
    );
    {
        rt::object!(
            p1 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_503_VALUE.p() })
            )
        );
        rt::scoped!(BasicPersistent<GCed, WeakPersistentPolicy>, p2 = BasicPersistent::<GCed, WeakPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_78_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            397
        );
        p2.assign_basic_persistent(p1);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            399
        );
        expect_eq_3!(Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get()), c"p1.Get()", c"p2.Get()", 400);
        expect_eq_2!(p1, p2.p(), BasicPersistent<GCed, WeakPersistentPolicy>, BasicPersistent<GCed, WeakPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 401);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        403
    );
    {
        rt::object!(
            p1 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_405_VALUE.p() })
            )
        );
        rt::object!(
            p2 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_242_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            409
        );
        p2.assign_basic_persistent(p1);
        // The old node from p2 must be dropped.
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            412
        );
        expect_eq_3!(Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get()), c"p1.Get()", c"p2.Get()", 413);
        expect_eq_2!(p1, p2, BasicPersistent<GCed, WeakPersistentPolicy>, BasicPersistent<GCed, WeakPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 414);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        416
    );
    {
        rt::object!(
            p1 = BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_565_VALUE.p() })
            )
        );
        rt::scoped!(BasicPersistent<GCed, WeakPersistentPolicy>, p2 = BasicPersistent::<GCed, WeakPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_61_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            421
        );
        p2.assign_basic_persistent_keep_location_policy(p1);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            423
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"p1.Get()".p(), c"p2.Get()".p(), Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        424,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(p1, p2.p(), BasicPersistent<DerivedGCed, WeakPersistentPolicy>, BasicPersistent<GCed, WeakPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 425);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        427
    );
    {
        rt::object!(
            prototype = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_450_VALUE.p() })
            )
        );
        rt::scoped!(
            VectorGCedBasicPersistentGCedWeakPersistentPolicy,
            vector = VectorGCedBasicPersistentGCedWeakPersistentPolicy::with_n(COPY_ASSIGNMENT_SLOTS)
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            433
        );
        let mut i: usize = 0;
        for p in rt::each(vector.begin_mut().__i, vector.end_mut().__i) {
            p.assign_basic_persistent(prototype);
            expect_eq!(
                Ptr::to(&mut i.wrapping_add(2)),
                Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
                usize,
                usize,
                c"i + 2",
                c"GetRegion<PersistentType>(heap).NodesInUse()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                437
            );
            i = i.wrapping_add(1);
        }
        vector.clear_2();
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            441
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        443
    );
}

pub unsafe fn copy_assignment_cross_thread_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        392
    );
    {
        rt::object!(
            p1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_160_VALUE.p() })
            )
        );
        rt::scoped!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, p2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_607_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            397
        );
        p2.assign(p1);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            399
        );
        expect_eq_3!(Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get()), c"p1.Get()", c"p2.Get()", 400);
        expect_eq_2!(p1, p2.p(), BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 401);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        403
    );
    {
        rt::object!(
            p1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_398_VALUE.p() })
            )
        );
        rt::object!(
            p2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_236_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            409
        );
        p2.assign(p1);
        // The old node from p2 must be dropped.
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            412
        );
        expect_eq_3!(Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get()), c"p1.Get()", c"p2.Get()", 413);
        expect_eq_2!(p1, p2, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 414);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        416
    );
    {
        rt::object!(
            p1 = BasicCrossThreadPersistent::<DerivedGCed, StrongCrossThreadPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_171_VALUE.p() })
            )
        );
        rt::scoped!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, p2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_350_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            421
        );
        p2.assign_other(p1);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            423
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"p1.Get()".p(), c"p2.Get()".p(), Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        424,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(p1, p2.p(), BasicCrossThreadPersistent<DerivedGCed, StrongCrossThreadPersistentPolicy>, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 425);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        427
    );
    {
        rt::object!(
            prototype = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_120_VALUE.p() })
            )
        );
        rt::scoped!(
            VectorGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy,
            vector =
                VectorGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy::with_n(COPY_ASSIGNMENT_SLOTS)
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            433
        );
        let mut i: usize = 0;
        for p in rt::each(vector.begin_mut().__i, vector.end_mut().__i) {
            p.assign(prototype);
            expect_eq!(
                Ptr::to(&mut i.wrapping_add(2)),
                Ptr::to(
                    &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                        .nodes_in_use()
                ),
                usize,
                usize,
                c"i + 2",
                c"GetRegion<PersistentType>(heap).NodesInUse()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                437
            );
            i = i.wrapping_add(1);
        }
        vector.clear_2();
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            441
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        443
    );
}

pub unsafe fn copy_assignment_weak_cross_thread_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        392
    );
    {
        rt::object!(
            p1 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_529_VALUE.p() })
            )
        );
        rt::scoped!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, p2 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_289_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            397
        );
        p2.assign(p1);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            399
        );
        expect_eq_3!(Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get()), c"p1.Get()", c"p2.Get()", 400);
        expect_eq_2!(p1, p2.p(), BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 401);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        403
    );
    {
        rt::object!(
            p1 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_154_VALUE.p() })
            )
        );
        rt::object!(
            p2 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_202_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            409
        );
        p2.assign(p1);
        // The old node from p2 must be dropped.
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            412
        );
        expect_eq_3!(Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get()), c"p1.Get()", c"p2.Get()", 413);
        expect_eq_2!(p1, p2, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 414);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        416
    );
    {
        rt::object!(
            p1 = BasicCrossThreadPersistent::<DerivedGCed, WeakCrossThreadPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_458_VALUE.p() })
            )
        );
        rt::scoped!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, p2 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_560_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            421
        );
        p2.assign_other(p1);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            423
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"p1.Get()".p(), c"p2.Get()".p(), Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        424,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(p1, p2.p(), BasicCrossThreadPersistent<DerivedGCed, WeakCrossThreadPersistentPolicy>, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 425);
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        427
    );
    {
        rt::object!(
            prototype = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_97_VALUE.p() })
            )
        );
        rt::scoped!(
            VectorGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy,
            vector = VectorGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy::with_n(COPY_ASSIGNMENT_SLOTS)
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            433
        );
        let mut i: usize = 0;
        for p in rt::each(vector.begin_mut().__i, vector.end_mut().__i) {
            p.assign(prototype);
            expect_eq!(
                Ptr::to(&mut i.wrapping_add(2)),
                Ptr::to(
                    &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(
                        heap
                    )
                    .nodes_in_use()
                ),
                usize,
                usize,
                c"i + 2",
                c"GetRegion<PersistentType>(heap).NodesInUse()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                437
            );
            i = i.wrapping_add(1);
        }
        vector.clear_2();
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            441
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        443
    );
}

pub const COPY_ASSIGNMENT_SLOTS: usize = 512;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestCopyAssignmentTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestCopyAssignmentTest, base: PersistentTest);

impl PersistentTestCopyAssignmentTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        copy_assignment_persistent(heap);
        copy_assignment_weak_persistent(heap);
        copy_assignment_cross_thread_persistent(heap);
        copy_assignment_weak_cross_thread_persistent(heap);
    }
}

pub static PERSISTENT_TEST_COPY_ASSIGNMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_copy_assignment_test_test_info() {
    *PERSISTENT_TEST_COPY_ASSIGNMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CopyAssignment".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    446,
                ))
                .0,
            ),
            get_type_id_persistent_test(),
            SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                446,
            ),
            SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                446,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPersistentTestCopyAssignmentTest>(
                    TestFactoryImpl::<PersistentTestCopyAssignmentTest>::new_persistent_test_copy_assignment_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PersistentTestCopyAssignmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_TEST_COPY_ASSIGNMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestCopyAssignmentTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestCopyAssignmentTest),
    pub delete: unsafe fn(*mut PersistentTestCopyAssignmentTest),
    pub set_up: unsafe fn(*mut PersistentTestCopyAssignmentTest),
    pub tear_down: unsafe fn(*mut PersistentTestCopyAssignmentTest),
    pub test_body: unsafe fn(*mut PersistentTestCopyAssignmentTest),
    pub setup: unsafe fn(*mut PersistentTestCopyAssignmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_COPY_ASSIGNMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentTestCopyAssignmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentTestCopyAssignmentTestVtable {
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

pub unsafe fn move_assignment_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        456
    );
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            p1 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_287_VALUE.p() })
            )
        );
        rt::scoped!(BasicPersistent<GCed, StrongPersistentPolicy>, p2 = BasicPersistent::<GCed, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_609_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            461
        );
        p2.assign_move(p1);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            463
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p2.get()), c"gced", c"p2.Get()", 464);
        // Moved-from-object is in the valid specified (nullptr) state.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"p1.Get()".p(), Ptr::null(), p1.get()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                    466,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        468
    );
    {
        rt::scoped!(BasicPersistent<GCed, StrongPersistentPolicy>, p1 = BasicPersistent::<GCed, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_273_VALUE.p() })));
        rt::object!(
            p2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_454_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            473
        );
        p2.assign_move(p1.p());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            475
        );
        // Moved-from-object is in the valid specified (nullptr) state.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"p2.Get()".p(), Ptr::null(), p2.get()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                    477,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        479
    );
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            p1 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_100_VALUE.p() })
            )
        );
        rt::object!(
            p2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_201_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            485
        );
        p2.assign_move(p1);
        // The old node from p2 must be dropped.
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            488
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p2.get()), c"gced", c"p2.Get()", 489);
        // Moved-from-object is in the valid specified (nullptr) state.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"p1.Get()".p(), Ptr::null(), p1.get()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                    491,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        493
    );
    {
        rt::object!(
            p1 = BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_358_VALUE.p() })
            )
        );
        rt::scoped!(BasicPersistent<GCed, StrongPersistentPolicy>, p2 = BasicPersistent::<GCed, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_395_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            498
        );
        // Move ctor is not heterogeneous - fall back to copy assignment.
        p2.assign_basic_persistent_keep_location_policy(p1);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            501
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"p1.Get()".p(), c"p2.Get()".p(), Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        502,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(p1, p2.p(), BasicPersistent<DerivedGCed, StrongPersistentPolicy>, BasicPersistent<GCed, StrongPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 503);
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        505
    );
}

pub unsafe fn move_assignment_weak_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        456
    );
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            p1 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_58_VALUE.p() })
            )
        );
        rt::scoped!(BasicPersistent<GCed, WeakPersistentPolicy>, p2 = BasicPersistent::<GCed, WeakPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_278_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            461
        );
        p2.assign_move(p1);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            463
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p2.get()), c"gced", c"p2.Get()", 464);
        // Moved-from-object is in the valid specified (nullptr) state.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"p1.Get()".p(), Ptr::null(), p1.get()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                    466,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        468
    );
    {
        rt::scoped!(BasicPersistent<GCed, WeakPersistentPolicy>, p1 = BasicPersistent::<GCed, WeakPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_216_VALUE.p() })));
        rt::object!(
            p2 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_477_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            473
        );
        p2.assign_move(p1.p());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            475
        );
        // Moved-from-object is in the valid specified (nullptr) state.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"p2.Get()".p(), Ptr::null(), p2.get()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                    477,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        479
    );
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            p1 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_585_VALUE.p() })
            )
        );
        rt::object!(
            p2 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_299_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            485
        );
        p2.assign_move(p1);
        // The old node from p2 must be dropped.
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            488
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p2.get()), c"gced", c"p2.Get()", 489);
        // Moved-from-object is in the valid specified (nullptr) state.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"p1.Get()".p(), Ptr::null(), p1.get()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                    491,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        493
    );
    {
        rt::object!(
            p1 = BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_94_VALUE.p() })
            )
        );
        rt::scoped!(BasicPersistent<GCed, WeakPersistentPolicy>, p2 = BasicPersistent::<GCed, WeakPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_325_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            498
        );
        // Move ctor is not heterogeneous - fall back to copy assignment.
        p2.assign_basic_persistent_keep_location_policy(p1);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            501
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"p1.Get()".p(), c"p2.Get()".p(), Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        502,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(p1, p2.p(), BasicPersistent<DerivedGCed, WeakPersistentPolicy>, BasicPersistent<GCed, WeakPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 503);
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        505
    );
}

pub unsafe fn move_assignment_cross_thread_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        456
    );
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            p1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_611_VALUE.p() })
            )
        );
        rt::scoped!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, p2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_553_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            461
        );
        p2.assign_move(p1);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            463
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p2.get()), c"gced", c"p2.Get()", 464);
        // Moved-from-object is in the valid specified (nullptr) state.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"p1.Get()".p(), Ptr::null(), p1.get()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                    466,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        468
    );
    {
        rt::scoped!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, p1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_28_VALUE.p() })));
        rt::object!(
            p2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_343_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            473
        );
        p2.assign_move(p1.p());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            475
        );
        // Moved-from-object is in the valid specified (nullptr) state.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"p2.Get()".p(), Ptr::null(), p2.get()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                    477,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        479
    );
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            p1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_219_VALUE.p() })
            )
        );
        rt::object!(
            p2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_73_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            485
        );
        p2.assign_move(p1);
        // The old node from p2 must be dropped.
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            488
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p2.get()), c"gced", c"p2.Get()", 489);
        // Moved-from-object is in the valid specified (nullptr) state.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"p1.Get()".p(), Ptr::null(), p1.get()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                    491,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        493
    );
    {
        rt::object!(
            p1 = BasicCrossThreadPersistent::<DerivedGCed, StrongCrossThreadPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_385_VALUE.p() })
            )
        );
        rt::scoped!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, p2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_327_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            498
        );
        // Move ctor is not heterogeneous - fall back to copy assignment.
        p2.assign_other(p1);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            501
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"p1.Get()".p(), c"p2.Get()".p(), Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        502,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(p1, p2.p(), BasicCrossThreadPersistent<DerivedGCed, StrongCrossThreadPersistentPolicy>, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 503);
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        505
    );
}

pub unsafe fn move_assignment_weak_cross_thread_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        456
    );
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            p1 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_109_VALUE.p() })
            )
        );
        rt::scoped!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, p2 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_6_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            461
        );
        p2.assign_move(p1);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            463
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p2.get()), c"gced", c"p2.Get()", 464);
        // Moved-from-object is in the valid specified (nullptr) state.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"p1.Get()".p(), Ptr::null(), p1.get()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                    466,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        468
    );
    {
        rt::scoped!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, p1 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_474_VALUE.p() })));
        rt::object!(
            p2 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_479_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            473
        );
        p2.assign_move(p1.p());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"0u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            475
        );
        // Moved-from-object is in the valid specified (nullptr) state.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"p2.Get()".p(), Ptr::null(), p2.get()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                    477,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        479
    );
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            p1 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_280_VALUE.p() })
            )
        );
        rt::object!(
            p2 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_312_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            485
        );
        p2.assign_move(p1);
        // The old node from p2 must be dropped.
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            488
        );
        expect_eq_3!(gced.p(), Ptr::to(&mut p2.get()), c"gced", c"p2.Get()", 489);
        // Moved-from-object is in the valid specified (nullptr) state.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"p1.Get()".p(), Ptr::null(), p1.get()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                    491,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        493
    );
    {
        rt::object!(
            p1 = BasicCrossThreadPersistent::<DerivedGCed, WeakCrossThreadPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_26_VALUE.p() })
            )
        );
        rt::scoped!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, p2 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_226_VALUE.p() })));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            498
        );
        // Move ctor is not heterogeneous - fall back to copy assignment.
        p2.assign_other(p1);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"2u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            501
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"p1.Get()".p(), c"p2.Get()".p(), Ptr::to(&mut p1.get()), Ptr::to(&mut p2.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        502,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(p1, p2.p(), BasicCrossThreadPersistent<DerivedGCed, WeakCrossThreadPersistentPolicy>, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, c"p1", c"p2", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 503);
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        505
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestMoveAssignmentTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestMoveAssignmentTest, base: PersistentTest);

impl PersistentTestMoveAssignmentTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        move_assignment_persistent(heap);
        move_assignment_weak_persistent(heap);
        move_assignment_cross_thread_persistent(heap);
        move_assignment_weak_cross_thread_persistent(heap);
    }
}

pub static PERSISTENT_TEST_MOVE_ASSIGNMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_move_assignment_test_test_info() {
    *PERSISTENT_TEST_MOVE_ASSIGNMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MoveAssignment".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    508,
                ))
                .0,
            ),
            get_type_id_persistent_test(),
            SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                508,
            ),
            SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                508,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPersistentTestMoveAssignmentTest>(
                    TestFactoryImpl::<PersistentTestMoveAssignmentTest>::new_persistent_test_move_assignment_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PersistentTestMoveAssignmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_TEST_MOVE_ASSIGNMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestMoveAssignmentTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestMoveAssignmentTest),
    pub delete: unsafe fn(*mut PersistentTestMoveAssignmentTest),
    pub set_up: unsafe fn(*mut PersistentTestMoveAssignmentTest),
    pub tear_down: unsafe fn(*mut PersistentTestMoveAssignmentTest),
    pub test_body: unsafe fn(*mut PersistentTestMoveAssignmentTest),
    pub setup: unsafe fn(*mut PersistentTestMoveAssignmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_MOVE_ASSIGNMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentTestMoveAssignmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentTestMoveAssignmentTestVtable {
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

pub unsafe fn member_assignment_persistent_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        519
    );
    {
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, m = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::scoped!(BasicPersistent<GCed, StrongPersistentPolicy>, p = BasicPersistent::<GCed, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_295_VALUE.p() })));
        p.assign_g_ced(m);
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 525);
        expect_eq!(m, p.p(), BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, BasicPersistent<GCed, StrongPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 526);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            527
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        529
    );
}

pub unsafe fn member_assignment_persistent_untraced_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        519
    );
    {
        rt::local!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, m = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::scoped!(BasicPersistent<GCed, StrongPersistentPolicy>, p = BasicPersistent::<GCed, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_318_VALUE.p() })));
        p.assign_g_ced(m);
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 525);
        expect_eq!(m, p.p(), BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, BasicPersistent<GCed, StrongPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 526);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            527
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        529
    );
}

pub unsafe fn member_assignment_persistent_weak_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        519
    );
    {
        rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, m = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::scoped!(BasicPersistent<GCed, StrongPersistentPolicy>, p = BasicPersistent::<GCed, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_179_VALUE.p() })));
        p.assign_g_ced(m);
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 525);
        expect_eq!(m, p.p(), BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, BasicPersistent<GCed, StrongPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 526);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            527
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        529
    );
}

pub unsafe fn member_assignment_weak_persistent_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        519
    );
    {
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, m = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::scoped!(BasicPersistent<GCed, WeakPersistentPolicy>, p = BasicPersistent::<GCed, WeakPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_440_VALUE.p() })));
        p.assign_g_ced(m);
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 525);
        expect_eq!(m, p.p(), BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, BasicPersistent<GCed, WeakPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 526);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            527
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        529
    );
}

pub unsafe fn member_assignment_weak_persistent_untraced_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        519
    );
    {
        rt::local!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, m = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::scoped!(BasicPersistent<GCed, WeakPersistentPolicy>, p = BasicPersistent::<GCed, WeakPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_133_VALUE.p() })));
        p.assign_g_ced(m);
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 525);
        expect_eq!(m, p.p(), BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, BasicPersistent<GCed, WeakPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 526);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            527
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        529
    );
}

pub unsafe fn member_assignment_weak_persistent_weak_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        519
    );
    {
        rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, m = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::scoped!(BasicPersistent<GCed, WeakPersistentPolicy>, p = BasicPersistent::<GCed, WeakPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_418_VALUE.p() })));
        p.assign_g_ced(m);
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 525);
        expect_eq!(m, p.p(), BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, BasicPersistent<GCed, WeakPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 526);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            527
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        529
    );
}

pub unsafe fn member_assignment_cross_thread_persistent_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        519
    );
    {
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, m = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::scoped!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, p = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_394_VALUE.p() })));
        p.assign_basic_member::<StrongMemberTag, DijkstraWriteBarrierPolicy>({
            rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, v = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct_copy(m));
            *v
        });
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 525);
        expect_eq!(m, p.p(), BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 526);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            527
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        529
    );
}

pub unsafe fn member_assignment_cross_thread_persistent_untraced_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        519
    );
    {
        rt::local!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, m = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::scoped!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, p = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_486_VALUE.p() })));
        p.assign_basic_member::<UntracedMemberTag, NoWriteBarrierPolicy>({
            rt::local!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, v = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::construct_copy(m));
            *v
        });
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 525);
        expect_eq!(m, p.p(), BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 526);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            527
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        529
    );
}

pub unsafe fn member_assignment_cross_thread_persistent_weak_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        519
    );
    {
        rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, m = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::scoped!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, p = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_111_VALUE.p() })));
        p.assign_basic_member::<WeakMemberTag, DijkstraWriteBarrierPolicy>({
            rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, v = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct_copy(m));
            *v
        });
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 525);
        expect_eq!(m, p.p(), BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 526);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            527
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        529
    );
}

pub unsafe fn member_assignment_weak_cross_thread_persistent_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        519
    );
    {
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, m = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::scoped!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, p = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_469_VALUE.p() })));
        p.assign_basic_member::<StrongMemberTag, DijkstraWriteBarrierPolicy>({
            rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, v = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct_copy(m));
            *v
        });
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 525);
        expect_eq!(m, p.p(), BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 526);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            527
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        529
    );
}

pub unsafe fn member_assignment_weak_cross_thread_persistent_untraced_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        519
    );
    {
        rt::local!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, m = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::scoped!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, p = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_616_VALUE.p() })));
        p.assign_basic_member::<UntracedMemberTag, NoWriteBarrierPolicy>({
            rt::local!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, v = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::construct_copy(m));
            *v
        });
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 525);
        expect_eq!(m, p.p(), BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 526);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            527
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        529
    );
}

pub unsafe fn member_assignment_weak_cross_thread_persistent_weak_member(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        519
    );
    {
        rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, m = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::scoped!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, p = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_302_VALUE.p() })));
        p.assign_basic_member::<WeakMemberTag, DijkstraWriteBarrierPolicy>({
            rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, v = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct_copy(m));
            *v
        });
        expect_eq_3!(Ptr::to(&mut m.get()), Ptr::to(&mut p.get()), c"m.Get()", c"p.Get()", 525);
        expect_eq!(m, p.p(), BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, c"m", c"p", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 526);
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(
                &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                    .nodes_in_use()
            ),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            527
        );
    }
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        529
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestMemberAssignmentTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestMemberAssignmentTest, base: PersistentTest);

impl PersistentTestMemberAssignmentTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        member_assignment_persistent_member(heap);
        member_assignment_persistent_weak_member(heap);
        member_assignment_persistent_untraced_member(heap);
        member_assignment_weak_persistent_member(heap);
        member_assignment_weak_persistent_weak_member(heap);
        member_assignment_weak_persistent_untraced_member(heap);
        member_assignment_cross_thread_persistent_member(heap);
        member_assignment_cross_thread_persistent_weak_member(heap);
        member_assignment_cross_thread_persistent_untraced_member(heap);
        member_assignment_weak_cross_thread_persistent_member(heap);
        member_assignment_weak_cross_thread_persistent_weak_member(heap);
        member_assignment_weak_cross_thread_persistent_untraced_member(heap);
    }
}

pub static PERSISTENT_TEST_MEMBER_ASSIGNMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_member_assignment_test_test_info() {
    *PERSISTENT_TEST_MEMBER_ASSIGNMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MemberAssignment".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    532,
                ))
                .0,
            ),
            get_type_id_persistent_test(),
            SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                532,
            ),
            SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                532,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPersistentTestMemberAssignmentTest>(
                    TestFactoryImpl::<PersistentTestMemberAssignmentTest>::new_persistent_test_member_assignment_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PersistentTestMemberAssignmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_TEST_MEMBER_ASSIGNMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestMemberAssignmentTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestMemberAssignmentTest),
    pub delete: unsafe fn(*mut PersistentTestMemberAssignmentTest),
    pub set_up: unsafe fn(*mut PersistentTestMemberAssignmentTest),
    pub tear_down: unsafe fn(*mut PersistentTestMemberAssignmentTest),
    pub test_body: unsafe fn(*mut PersistentTestMemberAssignmentTest),
    pub setup: unsafe fn(*mut PersistentTestMemberAssignmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_MEMBER_ASSIGNMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentTestMemberAssignmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentTestMemberAssignmentTestVtable {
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

pub unsafe fn clear_test_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        550
    );
    rt::object!(
        p = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_605_VALUE.p() })
        )
    );
    expect_eq!(
        Ptr::to(&mut 1),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"1u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        553
    );
    expect_ne!(
        Ptr::to(&mut Ptr::null()),
        Ptr::to(&mut p.get()),
        GCed,
        c"p.Get()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        554
    );
    p.clear();
    expect_eq_6!(
        Ptr::null(),
        p.get(),
        GCed,
        c"p.Get()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        556
    );
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        557
    );
}

pub unsafe fn clear_test_weak_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        550
    );
    rt::object!(
        p = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_598_VALUE.p() })
        )
    );
    expect_eq!(
        Ptr::to(&mut 1),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"1u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        553
    );
    expect_ne!(
        Ptr::to(&mut Ptr::null()),
        Ptr::to(&mut p.get()),
        GCed,
        c"p.Get()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        554
    );
    p.clear();
    expect_eq_6!(
        Ptr::null(),
        p.get(),
        GCed,
        c"p.Get()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        556
    );
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        557
    );
}

pub unsafe fn clear_test_cross_thread_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        550
    );
    rt::object!(
        p = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_227_VALUE.p() })
        )
    );
    expect_eq!(
        Ptr::to(&mut 1),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"1u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        553
    );
    expect_ne!(
        Ptr::to(&mut Ptr::null()),
        Ptr::to(&mut p.get()),
        GCed,
        c"p.Get()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        554
    );
    p.clear();
    expect_eq_6!(
        Ptr::null(),
        p.get(),
        GCed,
        c"p.Get()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        556
    );
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        557
    );
}

pub unsafe fn clear_test_weak_cross_thread_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        550
    );
    rt::object!(
        p = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_473_VALUE.p() })
        )
    );
    expect_eq!(
        Ptr::to(&mut 1),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"1u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        553
    );
    expect_ne!(
        Ptr::to(&mut Ptr::null()),
        Ptr::to(&mut p.get()),
        GCed,
        c"p.Get()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        554
    );
    p.clear();
    expect_eq_6!(
        Ptr::null(),
        p.get(),
        GCed,
        c"p.Get()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        556
    );
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        557
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestClearTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestClearTest, base: PersistentTest);

impl PersistentTestClearTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        clear_test_persistent(heap);
        clear_test_weak_persistent(heap);
        clear_test_cross_thread_persistent(heap);
        clear_test_weak_cross_thread_persistent(heap);
    }
}

pub static PERSISTENT_TEST_CLEAR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_clear_test_test_info() {
    *PERSISTENT_TEST_CLEAR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Clear".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    560,
                ))
                .0,
            ),
            get_type_id_persistent_test(),
            SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                560,
            ),
            SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                560,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPersistentTestClearTest>(TestFactoryImpl::<
                    PersistentTestClearTest,
                >::new_persistent_test_clear_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PersistentTestClearTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_TEST_CLEAR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestClearTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestClearTest),
    pub delete: unsafe fn(*mut PersistentTestClearTest),
    pub set_up: unsafe fn(*mut PersistentTestClearTest),
    pub tear_down: unsafe fn(*mut PersistentTestClearTest),
    pub test_body: unsafe fn(*mut PersistentTestClearTest),
    pub setup: unsafe fn(*mut PersistentTestClearTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_CLEAR_TEST_VTABLE: rt::Const<(rt::VTable<PersistentTestClearTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PersistentTestClearTestVtable {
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

pub unsafe fn release_test_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        570
    );
    let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
    rt::object!(
        p = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
            gced,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_244_VALUE.p() })
        )
    );
    expect_eq!(
        Ptr::to(&mut 1),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"1u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        573
    );
    expect_ne!(
        Ptr::to(&mut Ptr::null()),
        Ptr::to(&mut p.get()),
        GCed,
        c"p.Get()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        574
    );
    let raw = p.release();
    expect_eq_3!(gced.p(), raw.p(), c"gced", c"raw", 576);
    expect_eq_6!(
        Ptr::null(),
        p.get(),
        GCed,
        c"p.Get()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        577
    );
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        578
    );
}

pub unsafe fn release_test_weak_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        570
    );
    let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
    rt::object!(
        p = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
            gced,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_279_VALUE.p() })
        )
    );
    expect_eq!(
        Ptr::to(&mut 1),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"1u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        573
    );
    expect_ne!(
        Ptr::to(&mut Ptr::null()),
        Ptr::to(&mut p.get()),
        GCed,
        c"p.Get()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        574
    );
    let raw = p.release();
    expect_eq_3!(gced.p(), raw.p(), c"gced", c"raw", 576);
    expect_eq_6!(
        Ptr::null(),
        p.get(),
        GCed,
        c"p.Get()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        577
    );
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        578
    );
}

pub unsafe fn release_test_cross_thread_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        570
    );
    let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
    rt::object!(
        p = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
            gced,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_621_VALUE.p() })
        )
    );
    expect_eq!(
        Ptr::to(&mut 1),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"1u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        573
    );
    expect_ne!(
        Ptr::to(&mut Ptr::null()),
        Ptr::to(&mut p.get()),
        GCed,
        c"p.Get()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        574
    );
    let raw = p.release();
    expect_eq_3!(gced.p(), raw.p(), c"gced", c"raw", 576);
    expect_eq_6!(
        Ptr::null(),
        p.get(),
        GCed,
        c"p.Get()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        577
    );
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        578
    );
}

pub unsafe fn release_test_weak_cross_thread_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        570
    );
    let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
    rt::object!(
        p = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
            gced,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_77_VALUE.p() })
        )
    );
    expect_eq!(
        Ptr::to(&mut 1),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"1u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        573
    );
    expect_ne!(
        Ptr::to(&mut Ptr::null()),
        Ptr::to(&mut p.get()),
        GCed,
        c"p.Get()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        574
    );
    let raw = p.release();
    expect_eq_3!(gced.p(), raw.p(), c"gced", c"raw", 576);
    expect_eq_6!(
        Ptr::null(),
        p.get(),
        GCed,
        c"p.Get()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        577
    );
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(
            &mut get_region::<CrossThreadPersistentRegion, PersistentRegionTraitWeakCrossThreadPersistent>(heap)
                .nodes_in_use()
        ),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        578
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestReleaseTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestReleaseTest, base: PersistentTest);

impl PersistentTestReleaseTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        release_test_persistent(heap);
        release_test_weak_persistent(heap);
        release_test_cross_thread_persistent(heap);
        release_test_weak_cross_thread_persistent(heap);
    }
}

pub static PERSISTENT_TEST_RELEASE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_release_test_test_info() {
    *PERSISTENT_TEST_RELEASE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Release".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    581,
                ))
                .0,
            ),
            get_type_id_persistent_test(),
            SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                581,
            ),
            SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                581,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPersistentTestReleaseTest>(TestFactoryImpl::<
                    PersistentTestReleaseTest,
                >::new_persistent_test_release_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PersistentTestReleaseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_TEST_RELEASE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestReleaseTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestReleaseTest),
    pub delete: unsafe fn(*mut PersistentTestReleaseTest),
    pub set_up: unsafe fn(*mut PersistentTestReleaseTest),
    pub tear_down: unsafe fn(*mut PersistentTestReleaseTest),
    pub test_body: unsafe fn(*mut PersistentTestReleaseTest),
    pub setup: unsafe fn(*mut PersistentTestReleaseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_RELEASE_TEST_VTABLE: rt::Const<(rt::VTable<PersistentTestReleaseTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PersistentTestReleaseTestVtable {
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

pub unsafe fn heterogeneous_conversion_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType1>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        592
    );
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType2>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        593
    );
    {
        rt::object!(
            persistent1 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_190_VALUE.p() })
            )
        );
        rt::object!(BasicPersistent<GCed, WeakPersistentPolicy>, persistent2 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_with_other_g_ced::<StrongPersistentPolicy>(persistent1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_239_VALUE.p() })));
        expect_eq_3!(
            Ptr::to(&mut persistent1.get()),
            Ptr::to(&mut persistent2.get()),
            c"persistent1.Get()",
            c"persistent2.Get()",
            598
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType1>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            599
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType2>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            600
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType1>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        602
    );
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType2>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        603
    );
    {
        rt::object!(
            persistent1 = BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_82_VALUE.p() })
            )
        );
        rt::object!(BasicPersistent<GCed, WeakPersistentPolicy>, persistent2 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_with_other::<DerivedGCed, StrongPersistentPolicy>(persistent1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_497_VALUE.p() })));
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"persistent1.Get()".p(), c"persistent2.Get()".p(), Ptr::to(&mut persistent1.get()), Ptr::to(&mut persistent2.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        608,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType1>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            609
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType2>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            610
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType1>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        612
    );
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType2>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        613
    );
    {
        rt::object!(
            persistent1 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_307_VALUE.p() })
            )
        );
        rt::scoped!(BasicPersistent<GCed, WeakPersistentPolicy>, persistent2 = BasicPersistent::<GCed, WeakPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_138_VALUE.p() })));
        persistent2.assign_basic_persistent_keep_location_policy_g_ced(persistent1);
        expect_eq_3!(
            Ptr::to(&mut persistent1.get()),
            Ptr::to(&mut persistent2.get()),
            c"persistent1.Get()",
            c"persistent2.Get()",
            619
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType1>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            620
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType2>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            621
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType1>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        623
    );
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType2>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        624
    );
    {
        rt::object!(
            persistent1 = BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_406_VALUE.p() })
            )
        );
        rt::scoped!(BasicPersistent<GCed, WeakPersistentPolicy>, persistent2 = BasicPersistent::<GCed, WeakPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_245_VALUE.p() })));
        persistent2.assign_basic_persistent_keep_location_policy(persistent1);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"persistent1.Get()".p(), c"persistent2.Get()".p(), Ptr::to(&mut persistent1.get()), Ptr::to(&mut persistent2.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType1>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            631
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType2>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            632
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType1>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        634
    );
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType2>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        635
    );
}

pub unsafe fn heterogeneous_conversion_weak_persistent(heap: Ptr<Heap>) {
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType1>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        592
    );
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType2>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        593
    );
    {
        rt::object!(
            persistent1 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_217_VALUE.p() })
            )
        );
        rt::object!(BasicPersistent<GCed, StrongPersistentPolicy>, persistent2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_with_other_g_ced::<WeakPersistentPolicy>(persistent1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_525_VALUE.p() })));
        expect_eq_3!(
            Ptr::to(&mut persistent1.get()),
            Ptr::to(&mut persistent2.get()),
            c"persistent1.Get()",
            c"persistent2.Get()",
            598
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType1>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            599
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType2>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            600
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType1>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        602
    );
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType2>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        603
    );
    {
        rt::object!(
            persistent1 = BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_620_VALUE.p() })
            )
        );
        rt::object!(BasicPersistent<GCed, StrongPersistentPolicy>, persistent2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_with_other::<DerivedGCed, WeakPersistentPolicy>(persistent1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_234_VALUE.p() })));
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"persistent1.Get()".p(), c"persistent2.Get()".p(), Ptr::to(&mut persistent1.get()), Ptr::to(&mut persistent2.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        608,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType1>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            609
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType2>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            610
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType1>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        612
    );
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType2>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        613
    );
    {
        rt::object!(
            persistent1 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_20_VALUE.p() })
            )
        );
        rt::scoped!(BasicPersistent<GCed, StrongPersistentPolicy>, persistent2 = BasicPersistent::<GCed, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_427_VALUE.p() })));
        persistent2.assign_basic_persistent_keep_location_policy_g_ced(persistent1);
        expect_eq_3!(
            Ptr::to(&mut persistent1.get()),
            Ptr::to(&mut persistent2.get()),
            c"persistent1.Get()",
            c"persistent2.Get()",
            619
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType1>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            620
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType2>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            621
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType1>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        623
    );
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType2>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        624
    );
    {
        rt::object!(
            persistent1 = BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_516_VALUE.p() })
            )
        );
        rt::scoped!(BasicPersistent<GCed, StrongPersistentPolicy>, persistent2 = BasicPersistent::<GCed, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_511_VALUE.p() })));
        persistent2.assign_basic_persistent_keep_location_policy(persistent1);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"persistent1.Get()".p(), c"persistent2.Get()".p(), Ptr::to(&mut persistent1.get()), Ptr::to(&mut persistent2.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType1>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            631
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"1u",
            c"GetRegion<PersistentType2>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            632
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType1>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        634
    );
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
        u32,
        usize,
        c"0u",
        c"GetRegion<PersistentType2>(heap).NodesInUse()",
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        635
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestHeterogeneousConversionTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestHeterogeneousConversionTest, base: PersistentTest);

impl PersistentTestHeterogeneousConversionTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        heterogeneous_conversion_persistent(heap);
        heterogeneous_conversion_weak_persistent(heap);
    }
}

pub static PERSISTENT_TEST_HETEROGENEOUS_CONVERSION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_heterogeneous_conversion_test_test_info() {
    *PERSISTENT_TEST_HETEROGENEOUS_CONVERSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0), c"HeterogeneousConversion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 638)).0), get_type_id_persistent_test(), SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), 638), SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), 638), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPersistentTestHeterogeneousConversionTest>(TestFactoryImpl::<PersistentTestHeterogeneousConversionTest>::new_persistent_test_heterogeneous_conversion_test())).0).release().cast())
    };
}

impl PersistentTestHeterogeneousConversionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PERSISTENT_TEST_HETEROGENEOUS_CONVERSION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestHeterogeneousConversionTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestHeterogeneousConversionTest),
    pub delete: unsafe fn(*mut PersistentTestHeterogeneousConversionTest),
    pub set_up: unsafe fn(*mut PersistentTestHeterogeneousConversionTest),
    pub tear_down: unsafe fn(*mut PersistentTestHeterogeneousConversionTest),
    pub test_body: unsafe fn(*mut PersistentTestHeterogeneousConversionTest),
    pub setup: unsafe fn(*mut PersistentTestHeterogeneousConversionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_HETEROGENEOUS_CONVERSION_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentTestHeterogeneousConversionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentTestHeterogeneousConversionTestVtable {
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
pub struct Parent {
    pub vptr: Ptr<rt::Table>,
}

impl Parent {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(PARENT_VTABLE)) } }

    #[inline]
    pub unsafe fn trace(&self, p1: Ptr<Visitor>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParentVtable {
    pub trace: unsafe fn(*const Parent, *mut Visitor),
}

pub static PARENT_VTABLE: rt::Const<(rt::VTable<ParentVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParentVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

rt::derives!(Parent as GarbageCollected<Parent>);

rt::forward!(Parent as Trace: trace(&self, p1: Ptr<Visitor>) = Self::trace);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Child {
    pub base: Parent,
}

rt::derives!(Child, base: Parent);

impl Child {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Parent::new() };
        this.vptr = Ptr::new(rt::table!(CHILD_VTABLE));
        this
    }
}

rt::forward!(Child as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChildVtable {
    pub trace: unsafe fn(*const Child, *mut Visitor),
}

pub static CHILD_VTABLE: rt::Const<(rt::VTable<ChildVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ChildVtable { trace: |p0, p1| unsafe { Ptr::new(p0 as *mut Parent).trace(Ptr::new(p1)) } },
},));

pub unsafe fn implicit_upcast_persistent(heap: Ptr<Heap>) {
    rt::scoped!(BasicPersistent<Child, StrongPersistentPolicy>, child = BasicPersistent::<Child, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_243_VALUE.p() })));
    rt::object!(BasicPersistent<Parent, StrongPersistentPolicy>, parent = BasicPersistent::<Parent, StrongPersistentPolicy>::construct_with_other::<Child, StrongPersistentPolicy>(child.p(), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_167_VALUE.p() })));
}

pub unsafe fn implicit_upcast_weak_persistent(heap: Ptr<Heap>) {
    rt::scoped!(BasicPersistent<Child, WeakPersistentPolicy>, child = BasicPersistent::<Child, WeakPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_57_VALUE.p() })));
    rt::object!(BasicPersistent<Parent, WeakPersistentPolicy>, parent = BasicPersistent::<Parent, WeakPersistentPolicy>::construct_with_other::<Child, WeakPersistentPolicy>(child.p(), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_423_VALUE.p() })));
}

pub unsafe fn implicit_upcast_cross_thread_persistent(heap: Ptr<Heap>) {
    rt::scoped!(BasicCrossThreadPersistent<Child, StrongCrossThreadPersistentPolicy>, child = BasicCrossThreadPersistent::<Child, StrongCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_12_VALUE.p() })));
    rt::object!(BasicCrossThreadPersistent<Parent, StrongCrossThreadPersistentPolicy>, parent = BasicCrossThreadPersistent::<Parent, StrongCrossThreadPersistentPolicy>::construct_with_other::<Child, StrongCrossThreadPersistentPolicy>(child.p(), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_252_VALUE.p() })));
}

pub unsafe fn implicit_upcast_weak_cross_thread_persistent(heap: Ptr<Heap>) {
    rt::scoped!(BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy>, child = BasicCrossThreadPersistent::<Child, WeakCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_113_VALUE.p() })));
    rt::object!(BasicCrossThreadPersistent<Parent, WeakCrossThreadPersistentPolicy>, parent = BasicCrossThreadPersistent::<Parent, WeakCrossThreadPersistentPolicy>::construct_with_other::<Child, WeakCrossThreadPersistentPolicy>(child.p(), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_112_VALUE.p() })));
}

pub unsafe fn explicit_downcast_persistent(heap: Ptr<Heap>) {
    rt::object!(
        parent = BasicPersistent::<Parent, StrongPersistentPolicy>::construct_parent(
            make_garbage_collected::<Child>(heap.get_allocation_handle()).cast(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_13_VALUE.p() })
        )
    );
    rt::object!(BasicPersistent<Child, StrongPersistentPolicy>, mut child = parent.to());
}

pub unsafe fn explicit_downcast_weak_persistent(heap: Ptr<Heap>) {
    rt::object!(
        parent = BasicPersistent::<Parent, WeakPersistentPolicy>::construct_parent(
            make_garbage_collected::<Child>(heap.get_allocation_handle()).cast(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_156_VALUE.p() })
        )
    );
    rt::object!(BasicPersistent<Child, WeakPersistentPolicy>, mut child = parent.to());
}

pub unsafe fn explicit_downcast_cross_thread_persistent(heap: Ptr<Heap>) {
    rt::object!(
        parent = BasicCrossThreadPersistent::<Parent, StrongCrossThreadPersistentPolicy>::construct_parent(
            make_garbage_collected::<Child>(heap.get_allocation_handle()).cast(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_157_VALUE.p() })
        )
    );
    rt::object!(BasicCrossThreadPersistent<Child, StrongCrossThreadPersistentPolicy>, mut child = parent.to());
}

pub unsafe fn explicit_downcast_weak_cross_thread_persistent(heap: Ptr<Heap>) {
    rt::object!(
        parent = BasicCrossThreadPersistent::<Parent, WeakCrossThreadPersistentPolicy>::construct_parent(
            make_garbage_collected::<Child>(heap.get_allocation_handle()).cast(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_426_VALUE.p() })
        )
    );
    rt::object!(BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy>, mut child = parent.to());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestImplicitUpcastTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestImplicitUpcastTest, base: PersistentTest);

impl PersistentTestImplicitUpcastTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        implicit_upcast_persistent(heap);
        implicit_upcast_weak_persistent(heap);
        implicit_upcast_cross_thread_persistent(heap);
        implicit_upcast_weak_cross_thread_persistent(heap);
    }
}

pub static PERSISTENT_TEST_IMPLICIT_UPCAST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_implicit_upcast_test_test_info() {
    *PERSISTENT_TEST_IMPLICIT_UPCAST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ImplicitUpcast".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    674,
                ))
                .0,
            ),
            get_type_id_persistent_test(),
            SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                674,
            ),
            SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                674,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPersistentTestImplicitUpcastTest>(
                    TestFactoryImpl::<PersistentTestImplicitUpcastTest>::new_persistent_test_implicit_upcast_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PersistentTestImplicitUpcastTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_TEST_IMPLICIT_UPCAST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestImplicitUpcastTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestImplicitUpcastTest),
    pub delete: unsafe fn(*mut PersistentTestImplicitUpcastTest),
    pub set_up: unsafe fn(*mut PersistentTestImplicitUpcastTest),
    pub tear_down: unsafe fn(*mut PersistentTestImplicitUpcastTest),
    pub test_body: unsafe fn(*mut PersistentTestImplicitUpcastTest),
    pub setup: unsafe fn(*mut PersistentTestImplicitUpcastTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_IMPLICIT_UPCAST_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentTestImplicitUpcastTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentTestImplicitUpcastTestVtable {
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
pub struct PersistentTestExplicitDowncastTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestExplicitDowncastTest, base: PersistentTest);

impl PersistentTestExplicitDowncastTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        explicit_downcast_persistent(heap);
        explicit_downcast_weak_persistent(heap);
        explicit_downcast_cross_thread_persistent(heap);
        explicit_downcast_weak_cross_thread_persistent(heap);
    }
}

pub static PERSISTENT_TEST_EXPLICIT_DOWNCAST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_explicit_downcast_test_test_info() {
    *PERSISTENT_TEST_EXPLICIT_DOWNCAST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ExplicitDowncast".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    682,
                ))
                .0,
            ),
            get_type_id_persistent_test(),
            SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                682,
            ),
            SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                682,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPersistentTestExplicitDowncastTest>(
                    TestFactoryImpl::<PersistentTestExplicitDowncastTest>::new_persistent_test_explicit_downcast_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PersistentTestExplicitDowncastTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_TEST_EXPLICIT_DOWNCAST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestExplicitDowncastTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestExplicitDowncastTest),
    pub delete: unsafe fn(*mut PersistentTestExplicitDowncastTest),
    pub set_up: unsafe fn(*mut PersistentTestExplicitDowncastTest),
    pub tear_down: unsafe fn(*mut PersistentTestExplicitDowncastTest),
    pub test_body: unsafe fn(*mut PersistentTestExplicitDowncastTest),
    pub setup: unsafe fn(*mut PersistentTestExplicitDowncastTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_EXPLICIT_DOWNCAST_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentTestExplicitDowncastTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentTestExplicitDowncastTestVtable {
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

pub unsafe fn equality_test_persistent_persistent(heap: Ptr<Heap>) {
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            persistent1 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_462_VALUE.p() })
            )
        );
        rt::object!(
            persistent2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_514_VALUE.p() })
            )
        );
        expect_true!(
            eq(persistent1, persistent2),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            698
        );
        expect_false!(
            ne(persistent1, persistent2),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            699
        );
        persistent2.assign_basic_persistent(persistent1);
        expect_true!(
            eq(persistent1, persistent2),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            701
        );
        expect_false_2!(
            ne(persistent1, persistent2),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            702
        );
    }
    rt::object!(
        persistent1 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_484_VALUE.p() })
        )
    );
    rt::object!(
        persistent2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_371_VALUE.p() })
        )
    );
    expect_true!(
        ne(persistent1, persistent2),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 != persistent2",
        709
    );
    expect_false_2!(
        eq(persistent1, persistent2),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 == persistent2",
        710
    );
}

pub unsafe fn equality_test_persistent_weak_persistent(heap: Ptr<Heap>) {
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            persistent1 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_543_VALUE.p() })
            )
        );
        rt::object!(
            persistent2 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_364_VALUE.p() })
            )
        );
        expect_true!(
            eq(persistent1, persistent2),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            698
        );
        expect_false!(
            ne(persistent1, persistent2),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            699
        );
        persistent2.assign_basic_persistent_keep_location_policy_g_ced(persistent1);
        expect_true!(
            eq(persistent1, persistent2),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            701
        );
        expect_false_2!(
            ne(persistent1, persistent2),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            702
        );
    }
    rt::object!(
        persistent1 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_24_VALUE.p() })
        )
    );
    rt::object!(
        persistent2 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_305_VALUE.p() })
        )
    );
    expect_true!(
        ne(persistent1, persistent2),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 != persistent2",
        709
    );
    expect_false_2!(
        eq(persistent1, persistent2),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 == persistent2",
        710
    );
}

pub unsafe fn equality_test_persistent_cross_thread_persistent(heap: Ptr<Heap>) {
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            persistent1 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_588_VALUE.p() })
            )
        );
        rt::object!(
            persistent2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_455_VALUE.p() })
            )
        );
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            698
        );
        expect_false!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            699
        );
        persistent2.assign_ptr(persistent1.to_ptr());
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            701
        );
        expect_false_2!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            702
        );
    }
    rt::object!(
        persistent1 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_413_VALUE.p() })
        )
    );
    rt::object!(
        persistent2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_92_VALUE.p() })
        )
    );
    expect_true!(
        persistent1.to_ptr() != persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 != persistent2",
        709
    );
    expect_false_2!(
        persistent1.to_ptr() == persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 == persistent2",
        710
    );
}

pub unsafe fn equality_test_persistent_weak_cross_thread_persistent(heap: Ptr<Heap>) {
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            persistent1 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_488_VALUE.p() })
            )
        );
        rt::object!(
            persistent2 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_570_VALUE.p() })
            )
        );
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            698
        );
        expect_false!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            699
        );
        persistent2.assign_ptr(persistent1.to_ptr());
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            701
        );
        expect_false_2!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            702
        );
    }
    rt::object!(
        persistent1 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_186_VALUE.p() })
        )
    );
    rt::object!(
        persistent2 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_194_VALUE.p() })
        )
    );
    expect_true!(
        persistent1.to_ptr() != persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 != persistent2",
        709
    );
    expect_false_2!(
        persistent1.to_ptr() == persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 == persistent2",
        710
    );
}

pub unsafe fn equality_test_weak_persistent_persistent(heap: Ptr<Heap>) {
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            persistent1 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_574_VALUE.p() })
            )
        );
        rt::object!(
            persistent2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_90_VALUE.p() })
            )
        );
        expect_true!(
            eq(persistent1, persistent2),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            698
        );
        expect_false!(
            ne(persistent1, persistent2),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            699
        );
        persistent2.assign_basic_persistent_keep_location_policy_g_ced(persistent1);
        expect_true!(
            eq(persistent1, persistent2),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            701
        );
        expect_false_2!(
            ne(persistent1, persistent2),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            702
        );
    }
    rt::object!(
        persistent1 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_510_VALUE.p() })
        )
    );
    rt::object!(
        persistent2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_332_VALUE.p() })
        )
    );
    expect_true!(
        ne(persistent1, persistent2),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 != persistent2",
        709
    );
    expect_false_2!(
        eq(persistent1, persistent2),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 == persistent2",
        710
    );
}

pub unsafe fn equality_test_weak_persistent_weak_persistent(heap: Ptr<Heap>) {
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            persistent1 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_277_VALUE.p() })
            )
        );
        rt::object!(
            persistent2 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_500_VALUE.p() })
            )
        );
        expect_true!(
            eq(persistent1, persistent2),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            698
        );
        expect_false!(
            ne(persistent1, persistent2),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            699
        );
        persistent2.assign_basic_persistent(persistent1);
        expect_true!(
            eq(persistent1, persistent2),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            701
        );
        expect_false_2!(
            ne(persistent1, persistent2),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            702
        );
    }
    rt::object!(
        persistent1 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_134_VALUE.p() })
        )
    );
    rt::object!(
        persistent2 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_387_VALUE.p() })
        )
    );
    expect_true!(
        ne(persistent1, persistent2),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 != persistent2",
        709
    );
    expect_false_2!(
        eq(persistent1, persistent2),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 == persistent2",
        710
    );
}

pub unsafe fn equality_test_weak_persistent_cross_thread_persistent(heap: Ptr<Heap>) {
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            persistent1 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_8_VALUE.p() })
            )
        );
        rt::object!(
            persistent2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_83_VALUE.p() })
            )
        );
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            698
        );
        expect_false!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            699
        );
        persistent2.assign_ptr(persistent1.to_ptr());
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            701
        );
        expect_false_2!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            702
        );
    }
    rt::object!(
        persistent1 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_300_VALUE.p() })
        )
    );
    rt::object!(
        persistent2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_340_VALUE.p() })
        )
    );
    expect_true!(
        persistent1.to_ptr() != persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 != persistent2",
        709
    );
    expect_false_2!(
        persistent1.to_ptr() == persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 == persistent2",
        710
    );
}

pub unsafe fn equality_test_weak_persistent_weak_cross_thread_persistent(heap: Ptr<Heap>) {
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            persistent1 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_108_VALUE.p() })
            )
        );
        rt::object!(
            persistent2 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_144_VALUE.p() })
            )
        );
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            698
        );
        expect_false!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            699
        );
        persistent2.assign_ptr(persistent1.to_ptr());
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            701
        );
        expect_false_2!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            702
        );
    }
    rt::object!(
        persistent1 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_261_VALUE.p() })
        )
    );
    rt::object!(
        persistent2 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_457_VALUE.p() })
        )
    );
    expect_true!(
        persistent1.to_ptr() != persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 != persistent2",
        709
    );
    expect_false_2!(
        persistent1.to_ptr() == persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 == persistent2",
        710
    );
}

pub unsafe fn equality_test_cross_thread_persistent_persistent(heap: Ptr<Heap>) {
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            persistent1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_368_VALUE.p() })
            )
        );
        rt::object!(
            persistent2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_496_VALUE.p() })
            )
        );
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            698
        );
        expect_false!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            699
        );
        persistent2.assign_2(persistent1.to_ptr());
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            701
        );
        expect_false_2!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            702
        );
    }
    rt::object!(
        persistent1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_389_VALUE.p() })
        )
    );
    rt::object!(
        persistent2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_617_VALUE.p() })
        )
    );
    expect_true!(
        persistent1.to_ptr() != persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 != persistent2",
        709
    );
    expect_false_2!(
        persistent1.to_ptr() == persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 == persistent2",
        710
    );
}

pub unsafe fn equality_test_cross_thread_persistent_weak_persistent(heap: Ptr<Heap>) {
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            persistent1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_9_VALUE.p() })
            )
        );
        rt::object!(
            persistent2 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_568_VALUE.p() })
            )
        );
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            698
        );
        expect_false!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            699
        );
        persistent2.assign_2(persistent1.to_ptr());
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            701
        );
        expect_false_2!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            702
        );
    }
    rt::object!(
        persistent1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_420_VALUE.p() })
        )
    );
    rt::object!(
        persistent2 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_559_VALUE.p() })
        )
    );
    expect_true!(
        persistent1.to_ptr() != persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 != persistent2",
        709
    );
    expect_false_2!(
        persistent1.to_ptr() == persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 == persistent2",
        710
    );
}

pub unsafe fn equality_test_cross_thread_persistent_cross_thread_persistent(heap: Ptr<Heap>) {
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            persistent1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_384_VALUE.p() })
            )
        );
        rt::object!(
            persistent2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_601_VALUE.p() })
            )
        );
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            698
        );
        expect_false!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            699
        );
        persistent2.assign(persistent1);
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            701
        );
        expect_false_2!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            702
        );
    }
    rt::object!(
        persistent1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_492_VALUE.p() })
        )
    );
    rt::object!(
        persistent2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_101_VALUE.p() })
        )
    );
    expect_true!(
        persistent1.to_ptr() != persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 != persistent2",
        709
    );
    expect_false_2!(
        persistent1.to_ptr() == persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 == persistent2",
        710
    );
}

pub unsafe fn equality_test_cross_thread_persistent_weak_cross_thread_persistent(heap: Ptr<Heap>) {
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            persistent1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_490_VALUE.p() })
            )
        );
        rt::object!(
            persistent2 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_599_VALUE.p() })
            )
        );
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            698
        );
        expect_false!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            699
        );
        persistent2.assign_other_g_ced(persistent1);
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            701
        );
        expect_false_2!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            702
        );
    }
    rt::object!(
        persistent1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_123_VALUE.p() })
        )
    );
    rt::object!(
        persistent2 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_137_VALUE.p() })
        )
    );
    expect_true!(
        persistent1.to_ptr() != persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 != persistent2",
        709
    );
    expect_false_2!(
        persistent1.to_ptr() == persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 == persistent2",
        710
    );
}

pub unsafe fn equality_test_weak_cross_thread_persistent_persistent(heap: Ptr<Heap>) {
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            persistent1 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_75_VALUE.p() })
            )
        );
        rt::object!(
            persistent2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_176_VALUE.p() })
            )
        );
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            698
        );
        expect_false!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            699
        );
        persistent2.assign_2(persistent1.to_ptr());
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            701
        );
        expect_false_2!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            702
        );
    }
    rt::object!(
        persistent1 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_448_VALUE.p() })
        )
    );
    rt::object!(
        persistent2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_524_VALUE.p() })
        )
    );
    expect_true!(
        persistent1.to_ptr() != persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 != persistent2",
        709
    );
    expect_false_2!(
        persistent1.to_ptr() == persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 == persistent2",
        710
    );
}

pub unsafe fn equality_test_weak_cross_thread_persistent_weak_persistent(heap: Ptr<Heap>) {
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            persistent1 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_499_VALUE.p() })
            )
        );
        rt::object!(
            persistent2 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_502_VALUE.p() })
            )
        );
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            698
        );
        expect_false!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            699
        );
        persistent2.assign_2(persistent1.to_ptr());
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            701
        );
        expect_false_2!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            702
        );
    }
    rt::object!(
        persistent1 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_562_VALUE.p() })
        )
    );
    rt::object!(
        persistent2 = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_489_VALUE.p() })
        )
    );
    expect_true!(
        persistent1.to_ptr() != persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 != persistent2",
        709
    );
    expect_false_2!(
        persistent1.to_ptr() == persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 == persistent2",
        710
    );
}

pub unsafe fn equality_test_weak_cross_thread_persistent_cross_thread_persistent(heap: Ptr<Heap>) {
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            persistent1 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_465_VALUE.p() })
            )
        );
        rt::object!(
            persistent2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_459_VALUE.p() })
            )
        );
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            698
        );
        expect_false!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            699
        );
        persistent2.assign_other_g_ced(persistent1);
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            701
        );
        expect_false_2!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            702
        );
    }
    rt::object!(
        persistent1 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_88_VALUE.p() })
        )
    );
    rt::object!(
        persistent2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_84_VALUE.p() })
        )
    );
    expect_true!(
        persistent1.to_ptr() != persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 != persistent2",
        709
    );
    expect_false_2!(
        persistent1.to_ptr() == persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 == persistent2",
        710
    );
}

pub unsafe fn equality_test_weak_cross_thread_persistent_weak_cross_thread_persistent(heap: Ptr<Heap>) {
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::object!(
            persistent1 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_328_VALUE.p() })
            )
        );
        rt::object!(
            persistent2 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_257_VALUE.p() })
            )
        );
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            698
        );
        expect_false!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            699
        );
        persistent2.assign(persistent1);
        expect_true!(
            persistent1.to_ptr() == persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 == persistent2",
            701
        );
        expect_false_2!(
            persistent1.to_ptr() != persistent2.to_ptr(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"persistent1 != persistent2",
            702
        );
    }
    rt::object!(
        persistent1 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_96_VALUE.p() })
        )
    );
    rt::object!(
        persistent2 = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
            make_garbage_collected::<GCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_482_VALUE.p() })
        )
    );
    expect_true!(
        persistent1.to_ptr() != persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 != persistent2",
        709
    );
    expect_false_2!(
        persistent1.to_ptr() == persistent2.to_ptr(),
        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
        c"persistent1 == persistent2",
        710
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestEqualityTestTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestEqualityTestTest, base: PersistentTest);

impl PersistentTestEqualityTestTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        equality_test_persistent_persistent(heap);
        equality_test_persistent_weak_persistent(heap);
        equality_test_persistent_cross_thread_persistent(heap);
        equality_test_persistent_weak_cross_thread_persistent(heap);
        equality_test_weak_persistent_persistent(heap);
        equality_test_weak_persistent_weak_persistent(heap);
        equality_test_weak_persistent_cross_thread_persistent(heap);
        equality_test_weak_persistent_weak_cross_thread_persistent(heap);
        equality_test_cross_thread_persistent_persistent(heap);
        equality_test_cross_thread_persistent_weak_persistent(heap);
        equality_test_cross_thread_persistent_cross_thread_persistent(heap);
        equality_test_cross_thread_persistent_weak_cross_thread_persistent(heap);
        equality_test_weak_cross_thread_persistent_persistent(heap);
        equality_test_weak_cross_thread_persistent_weak_persistent(heap);
        equality_test_weak_cross_thread_persistent_cross_thread_persistent(heap);
        equality_test_weak_cross_thread_persistent_weak_cross_thread_persistent(heap);
    }
}

pub static PERSISTENT_TEST_EQUALITY_TEST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_equality_test_test_test_info() {
    *PERSISTENT_TEST_EQUALITY_TEST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"EqualityTest".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    715,
                ))
                .0,
            ),
            get_type_id_persistent_test(),
            SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                715,
            ),
            SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                715,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPersistentTestEqualityTestTest>(
                    TestFactoryImpl::<PersistentTestEqualityTestTest>::new_persistent_test_equality_test_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PersistentTestEqualityTestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_TEST_EQUALITY_TEST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestEqualityTestTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestEqualityTestTest),
    pub delete: unsafe fn(*mut PersistentTestEqualityTestTest),
    pub set_up: unsafe fn(*mut PersistentTestEqualityTestTest),
    pub tear_down: unsafe fn(*mut PersistentTestEqualityTestTest),
    pub test_body: unsafe fn(*mut PersistentTestEqualityTestTest),
    pub setup: unsafe fn(*mut PersistentTestEqualityTestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_EQUALITY_TEST_TEST_VTABLE: rt::Const<(rt::VTable<PersistentTestEqualityTestTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PersistentTestEqualityTestTestVtable {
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
pub struct PersistentTestTraceStrongTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestTraceStrongTest, base: PersistentTest);

impl PersistentTestTraceStrongTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        rt::scoped!(
            VectorGCedBasicPersistentGCedStrongPersistentPolicy,
            vec = VectorGCedBasicPersistentGCedStrongPersistentPolicy::with_n(TEST_BODY_ITEMS)
        );
        for p in rt::each(vec.begin_mut().__i, vec.end_mut().__i) {
            p.assign_2(make_garbage_collected::<GCed>(self.get_allocation_handle()));
        }
        {
            *TRACE_CALL_COUNT.p().m() = 0;
            rt::scoped!(TestRootVisitor, v = TestRootVisitor::new());
            get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).iterate(v.base.base.p());
            expect_eq!(
                TEST_BODY_ITEMS_STATIC.p(),
                TRACE_CALL_COUNT.p(),
                usize,
                usize,
                c"kItems",
                c"GCed::trace_call_count",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                750
            );
            expect_eq_2!(
                TEST_BODY_ITEMS_STATIC.p(),
                Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
                usize,
                usize,
                c"kItems",
                c"GetRegion<Persistent>(heap).NodesInUse()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                751
            );
        }
        {
            *TRACE_CALL_COUNT.p().m() = 0;
            vec.index_mut(0).clear();
            vec.index_mut(512 / 2).clear();
            vec.index_mut(512 / 4).clear();
            vec.index_mut(512 - 1).clear();
            rt::scoped!(TestRootVisitor, v = TestRootVisitor::new());
            get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).iterate(v.base.base.p());
            expect_eq!(
                Ptr::to(&mut (512 - 4)),
                TRACE_CALL_COUNT.p(),
                usize,
                usize,
                c"kItems - 4",
                c"GCed::trace_call_count",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                761
            );
            expect_eq_2!(
                Ptr::to(&mut (512 - 4)),
                Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
                usize,
                usize,
                c"kItems - 4",
                c"GetRegion<Persistent>(heap).NodesInUse()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                762
            );
        }
        *TRACE_CALL_COUNT.p().m() = 0;
        vec.clear_2();
        rt::scoped!(TestRootVisitor, v = TestRootVisitor::new());
        get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).iterate(v.base.base.p());
        expect_eq!(
            Ptr::to(&mut 0),
            TRACE_CALL_COUNT.p(),
            u32,
            usize,
            c"0u",
            c"GCed::trace_call_count",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            769
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<Persistent>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            770
        );
    }
}

pub static PERSISTENT_TEST_TRACE_STRONG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_trace_strong_test_test_info() {
    *PERSISTENT_TEST_TRACE_STRONG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TraceStrong".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    739,
                ))
                .0,
            ),
            get_type_id_persistent_test(),
            SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                739,
            ),
            SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                739,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPersistentTestTraceStrongTest>(
                    TestFactoryImpl::<PersistentTestTraceStrongTest>::new_persistent_test_trace_strong_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub const TEST_BODY_ITEMS: usize = 512;

pub static TEST_BODY_ITEMS_STATIC: rt::Const<usize> = rt::Const::new(TEST_BODY_ITEMS);

impl PersistentTestTraceStrongTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_TEST_TRACE_STRONG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestTraceStrongTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestTraceStrongTest),
    pub delete: unsafe fn(*mut PersistentTestTraceStrongTest),
    pub set_up: unsafe fn(*mut PersistentTestTraceStrongTest),
    pub tear_down: unsafe fn(*mut PersistentTestTraceStrongTest),
    pub test_body: unsafe fn(*mut PersistentTestTraceStrongTest),
    pub setup: unsafe fn(*mut PersistentTestTraceStrongTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_TRACE_STRONG_TEST_VTABLE: rt::Const<(rt::VTable<PersistentTestTraceStrongTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PersistentTestTraceStrongTestVtable {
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
pub struct PersistentTestTraceWeakTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestTraceWeakTest, base: PersistentTest);

impl PersistentTestTraceWeakTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        rt::scoped!(
            VectorGCedBasicPersistentGCedWeakPersistentPolicy,
            vec = VectorGCedBasicPersistentGCedWeakPersistentPolicy::with_n(
                PERSISTENT_TEST_TRACE_WEAK_TEST_TEST_BODY_ITEMS
            )
        );
        for p in rt::each(vec.begin_mut().__i, vec.end_mut().__i) {
            p.assign_2(make_garbage_collected::<GCed>(self.get_allocation_handle()));
        }
        *TRACE_CALL_COUNT.p().m() = 0;
        rt::scoped!(TestRootVisitor, v = TestRootVisitor::new());
        get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).iterate(v.base.base.p());
        let callbacks = v.weak_callbacks();
        expect_eq!(
            PERSISTENT_TEST_TRACE_WEAK_TEST_TEST_BODY_ITEMS_STATIC.p(),
            Ptr::to(&mut callbacks.size()),
            usize,
            usize,
            c"kItems",
            c"callbacks.size()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            785
        );
        expect_eq!(
            PERSISTENT_TEST_TRACE_WEAK_TEST_TEST_BODY_ITEMS_STATIC.p(),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            usize,
            usize,
            c"kItems",
            c"GetRegion<WeakPersistent>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            786
        );
        v.process_weak_callbacks();
        for p in rt::each(vec.begin_mut().__i, vec.end_mut().__i) {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"p.Get()".p(), Ptr::null(), p.get()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        790,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_region::<PersistentRegion, PersistentRegionTraitWeakPersistent>(heap).nodes_in_use()),
            u32,
            usize,
            c"0u",
            c"GetRegion<WeakPersistent>(heap).NodesInUse()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            792
        );
    }
}

pub static PERSISTENT_TEST_TRACE_WEAK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_trace_weak_test_test_info() {
    *PERSISTENT_TEST_TRACE_WEAK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TraceWeak".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    774,
                ))
                .0,
            ),
            get_type_id_persistent_test(),
            SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                774,
            ),
            SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                774,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPersistentTestTraceWeakTest>(
                    TestFactoryImpl::<PersistentTestTraceWeakTest>::new_persistent_test_trace_weak_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub const PERSISTENT_TEST_TRACE_WEAK_TEST_TEST_BODY_ITEMS: usize = 512;

pub static PERSISTENT_TEST_TRACE_WEAK_TEST_TEST_BODY_ITEMS_STATIC: rt::Const<usize> =
    rt::Const::new(PERSISTENT_TEST_TRACE_WEAK_TEST_TEST_BODY_ITEMS);

impl PersistentTestTraceWeakTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_TEST_TRACE_WEAK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestTraceWeakTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestTraceWeakTest),
    pub delete: unsafe fn(*mut PersistentTestTraceWeakTest),
    pub set_up: unsafe fn(*mut PersistentTestTraceWeakTest),
    pub tear_down: unsafe fn(*mut PersistentTestTraceWeakTest),
    pub test_body: unsafe fn(*mut PersistentTestTraceWeakTest),
    pub setup: unsafe fn(*mut PersistentTestTraceWeakTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_TRACE_WEAK_TEST_VTABLE: rt::Const<(rt::VTable<PersistentTestTraceWeakTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PersistentTestTraceWeakTestVtable {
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
pub struct PersistentTestClearOnHeapDestructionTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestClearOnHeapDestructionTest, base: PersistentTest);

impl PersistentTestClearOnHeapDestructionTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(BasicPersistent<GCed, StrongPersistentPolicy>, persistent = BasicPersistent::<GCed, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_586_VALUE.p() })));
        rt::scoped!(BasicPersistent<GCed, WeakPersistentPolicy>, weak_persistent = BasicPersistent::<GCed, WeakPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_526_VALUE.p() })));
        // Create another heap that can be destroyed during the test.
        rt::scoped!(unique_ptr<Heap, default_delete<Heap>>, heap = {
            rt::scoped!(shared_ptr<TestPlatform>, t = self.get_platform_handle());
            let a = <shared_ptr<Platform>>::from_shared_ptr(t.p());
            rt::object!(t_2 = HeapOptions::default());
            Heap::create(a, t_2)
        });
        persistent.assign_2(make_garbage_collected::<GCed>(heap.get_allocation_handle()));
        weak_persistent.assign_2(make_garbage_collected::<GCed>(heap.get_allocation_handle()));
        rt::scoped!(BasicPersistent<GCed, StrongPersistentPolicy>, persistent_sentinel = BasicPersistent::<GCed, StrongPersistentPolicy>::with_value(SENTINEL_POINTER, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_86_VALUE.p() })));
        rt::scoped!(BasicPersistent<GCed, WeakPersistentPolicy>, weak_persistent_sentinel = BasicPersistent::<GCed, WeakPersistentPolicy>::with_value(SENTINEL_POINTER, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_541_VALUE.p() })));
        let _cross_thread_persistent_sentinel =
            rt::scoped(BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::with_value(
                SENTINEL_POINTER,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_618_VALUE.p() }),
            ));
        let _cross_thread_weak_persistent_sentinel =
            rt::scoped(BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::with_value(
                SENTINEL_POINTER,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_255_VALUE.p() }),
            ));
        heap.reset::<(), (), (), ()>(Ptr::null());
        expect_eq_6!(Ptr::to(&mut Ptr::null()), persistent.p(), BasicPersistent<GCed, StrongPersistentPolicy>, c"nullptr", c"persistent", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 811);
        expect_eq_6!(Ptr::to(&mut Ptr::null()), weak_persistent.p(), BasicPersistent<GCed, WeakPersistentPolicy>, c"nullptr", c"weak_persistent", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 812);
        // Sentinel values survive as they do not represent actual heap objects.
        expect_eq!(SENTINEL_POINTER_STATIC.p(), persistent_sentinel.p(), SentinelPointer, BasicPersistent<GCed, StrongPersistentPolicy>, c"kSentinelPointer", c"persistent_sentinel", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 814);
        expect_eq_2!(SENTINEL_POINTER_STATIC.p(), weak_persistent_sentinel.p(), SentinelPointer, BasicPersistent<GCed, WeakPersistentPolicy>, c"kSentinelPointer", c"weak_persistent_sentinel", c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc", 815);
    }
}

pub static PERSISTENT_TEST_CLEAR_ON_HEAP_DESTRUCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_clear_on_heap_destruction_test_test_info() {
    *PERSISTENT_TEST_CLEAR_ON_HEAP_DESTRUCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0), c"ClearOnHeapDestruction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 795)).0), get_type_id_persistent_test(), SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), 795), SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), 795), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPersistentTestClearOnHeapDestructionTest>(TestFactoryImpl::<PersistentTestClearOnHeapDestructionTest>::new_persistent_test_clear_on_heap_destruction_test())).0).release().cast())
    };
}

impl PersistentTestClearOnHeapDestructionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PERSISTENT_TEST_CLEAR_ON_HEAP_DESTRUCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestClearOnHeapDestructionTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestClearOnHeapDestructionTest),
    pub delete: unsafe fn(*mut PersistentTestClearOnHeapDestructionTest),
    pub set_up: unsafe fn(*mut PersistentTestClearOnHeapDestructionTest),
    pub tear_down: unsafe fn(*mut PersistentTestClearOnHeapDestructionTest),
    pub test_body: unsafe fn(*mut PersistentTestClearOnHeapDestructionTest),
    pub setup: unsafe fn(*mut PersistentTestClearOnHeapDestructionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_CLEAR_ON_HEAP_DESTRUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentTestClearOnHeapDestructionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentTestClearOnHeapDestructionTestVtable {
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
pub struct PersistentTestLocalizedPersistentTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestLocalizedPersistentTest, base: PersistentTest);

impl PersistentTestLocalizedPersistentTest {
    pub unsafe fn test_body(&self) {
        let gced = make_garbage_collected::<GCed>(self.get_allocation_handle());
        {
            let expected_loc = SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_16_VALUE.p() });
            rt::object!(
                p = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_47_VALUE.p() })
                )
            );
            let actual_loc = p.base_location_policy.location();
            expect_streq!(
                expected_loc.function(),
                actual_loc.function(),
                c"expected_loc.Function()",
                c"actual_loc.Function()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                824
            );
            expect_streq!(
                expected_loc.file_name(),
                actual_loc.file_name(),
                c"expected_loc.FileName()",
                c"actual_loc.FileName()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                825
            );
            expect_eq_2!(
                Ptr::to(&mut expected_loc.line().wrapping_add(1)),
                Ptr::to(&mut actual_loc.line()),
                usize,
                usize,
                c"expected_loc.Line() + 1",
                c"actual_loc.Line()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                826
            );
        }
        {
            let expected_loc = SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_230_VALUE.p() });
            rt::object!(
                p = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_354_VALUE.p() })
                )
            );
            let actual_loc = p.base_location_policy.location();
            expect_streq!(
                expected_loc.function(),
                actual_loc.function(),
                c"expected_loc.Function()",
                c"actual_loc.Function()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                832
            );
            expect_streq!(
                expected_loc.file_name(),
                actual_loc.file_name(),
                c"expected_loc.FileName()",
                c"actual_loc.FileName()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                833
            );
            expect_eq_2!(
                Ptr::to(&mut expected_loc.line().wrapping_add(1)),
                Ptr::to(&mut actual_loc.line()),
                usize,
                usize,
                c"expected_loc.Line() + 1",
                c"actual_loc.Line()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                834
            );
        }
        {
            // Copy ctor doesn't copy source location.
            rt::object!(
                p1 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_342_VALUE.p() })
                )
            );
            rt::object!(
                p2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_copy(
                    p1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_37_VALUE.p() })
                )
            );
            expect_streq!(
                p1.base_location_policy.location().function(),
                p2.base_location_policy.location().function(),
                c"p1.Location().Function()",
                c"p2.Location().Function()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                840
            );
            expect_streq!(
                p1.base_location_policy.location().file_name(),
                p2.base_location_policy.location().file_name(),
                c"p1.Location().FileName()",
                c"p2.Location().FileName()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                841
            );
            expect_eq_2!(
                Ptr::to(&mut p1.base_location_policy.location().line().wrapping_add(1)),
                Ptr::to(&mut p2.base_location_policy.location().line()),
                usize,
                usize,
                c"p1.Location().Line() + 1",
                c"p2.Location().Line()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                842
            );
        }
        {
            // Copy ctor doesn't copy source location.
            rt::object!(
                p1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_62_VALUE.p() })
                )
            );
            rt::object!(
                p2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_copy(
                    p1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_556_VALUE.p() })
                )
            );
            expect_streq!(
                p1.base_location_policy.location().function(),
                p2.base_location_policy.location().function(),
                c"p1.Location().Function()",
                c"p2.Location().Function()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                848
            );
            expect_streq!(
                p1.base_location_policy.location().file_name(),
                p2.base_location_policy.location().file_name(),
                c"p1.Location().FileName()",
                c"p2.Location().FileName()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                849
            );
            expect_eq_2!(
                Ptr::to(&mut p1.base_location_policy.location().line().wrapping_add(1)),
                Ptr::to(&mut p2.base_location_policy.location().line()),
                usize,
                usize,
                c"p1.Location().Line() + 1",
                c"p2.Location().Line()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                850
            );
        }
        {
            // Copy assignment doesn't copy source location.
            rt::object!(
                p1 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_400_VALUE.p() })
                )
            );
            rt::scoped!(BasicPersistent<GCed, StrongPersistentPolicy>, p2 = BasicPersistent::<GCed, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_339_VALUE.p() })));
            p2.assign_basic_persistent(p1);
            expect_streq!(
                p1.base_location_policy.location().function(),
                p2.base_location_policy.location().function(),
                c"p1.Location().Function()",
                c"p2.Location().Function()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                857
            );
            expect_streq!(
                p1.base_location_policy.location().file_name(),
                p2.base_location_policy.location().file_name(),
                c"p1.Location().FileName()",
                c"p2.Location().FileName()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                858
            );
            expect_eq_2!(
                Ptr::to(&mut p1.base_location_policy.location().line().wrapping_add(1)),
                Ptr::to(&mut p2.base_location_policy.location().line()),
                usize,
                usize,
                c"p1.Location().Line() + 1",
                c"p2.Location().Line()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                859
            );
        }
        {
            // Copy assignment doesn't copy source location.
            rt::object!(
                p1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_456_VALUE.p() })
                )
            );
            rt::scoped!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, p2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_438_VALUE.p() })));
            p2.assign(p1);
            expect_streq!(
                p1.base_location_policy.location().function(),
                p2.base_location_policy.location().function(),
                c"p1.Location().Function()",
                c"p2.Location().Function()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                866
            );
            expect_streq!(
                p1.base_location_policy.location().file_name(),
                p2.base_location_policy.location().file_name(),
                c"p1.Location().FileName()",
                c"p2.Location().FileName()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                867
            );
            expect_eq_2!(
                Ptr::to(&mut p1.base_location_policy.location().line().wrapping_add(1)),
                Ptr::to(&mut p2.base_location_policy.location().line()),
                usize,
                usize,
                c"p1.Location().Line() + 1",
                c"p2.Location().Line()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                868
            );
        }
        {
            // Clearing doesn't clear source location.
            rt::object!(
                p1 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_204_VALUE.p() })
                )
            );
            rt::object!(
                p2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_250_VALUE.p() })
                )
            );
            p2.clear();
            expect_streq!(
                p1.base_location_policy.location().function(),
                p2.base_location_policy.location().function(),
                c"p1.Location().Function()",
                c"p2.Location().Function()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                875
            );
            expect_streq!(
                p1.base_location_policy.location().file_name(),
                p2.base_location_policy.location().file_name(),
                c"p1.Location().FileName()",
                c"p2.Location().FileName()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                876
            );
            expect_eq_2!(
                Ptr::to(&mut p1.base_location_policy.location().line().wrapping_add(1)),
                Ptr::to(&mut p2.base_location_policy.location().line()),
                usize,
                usize,
                c"p1.Location().Line() + 1",
                c"p2.Location().Line()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                877
            );
        }
        {
            // Clearing doesn't clear source location.
            rt::object!(
                p1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_563_VALUE.p() })
                )
            );
            rt::object!(
                p2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_417_VALUE.p() })
                )
            );
            p2.clear();
            expect_streq!(
                p1.base_location_policy.location().function(),
                p2.base_location_policy.location().function(),
                c"p1.Location().Function()",
                c"p2.Location().Function()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                884
            );
            expect_streq!(
                p1.base_location_policy.location().file_name(),
                p2.base_location_policy.location().file_name(),
                c"p1.Location().FileName()",
                c"p2.Location().FileName()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                885
            );
            expect_eq_2!(
                Ptr::to(&mut p1.base_location_policy.location().line().wrapping_add(1)),
                Ptr::to(&mut p2.base_location_policy.location().line()),
                usize,
                usize,
                c"p1.Location().Line() + 1",
                c"p2.Location().Line()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                886
            );
        }
        {
            rt::object!(
                p1 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_248_VALUE.p() })
                )
            );
            let expected_loc = p1.base_location_policy.location();
            rt::object!(p2 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_move(p1));
            expect_streq!(
                expected_loc.function(),
                p2.base_location_policy.location().function(),
                c"expected_loc.Function()",
                c"p2.Location().Function()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                892
            );
            expect_streq!(
                expected_loc.file_name(),
                p2.base_location_policy.location().file_name(),
                c"expected_loc.FileName()",
                c"p2.Location().FileName()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                893
            );
            expect_eq_2!(
                Ptr::to(&mut expected_loc.line()),
                Ptr::to(&mut p2.base_location_policy.location().line()),
                usize,
                usize,
                c"expected_loc.Line()",
                c"p2.Location().Line()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                894
            );
        }
        {
            rt::object!(
                p1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_351_VALUE.p() })
                )
            );
            let expected_loc = p1.base_location_policy.location();
            rt::object!(p2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_move(p1));
            expect_streq!(
                expected_loc.function(),
                p2.base_location_policy.location().function(),
                c"expected_loc.Function()",
                c"p2.Location().Function()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                900
            );
            expect_streq!(
                expected_loc.file_name(),
                p2.base_location_policy.location().file_name(),
                c"expected_loc.FileName()",
                c"p2.Location().FileName()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                901
            );
            expect_eq_2!(
                Ptr::to(&mut expected_loc.line()),
                Ptr::to(&mut p2.base_location_policy.location().line()),
                usize,
                usize,
                c"expected_loc.Line()",
                c"p2.Location().Line()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                902
            );
        }
        {
            rt::object!(
                p1 = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_188_VALUE.p() })
                )
            );
            let expected_loc = p1.base_location_policy.location();
            rt::scoped!(BasicPersistent<GCed, StrongPersistentPolicy>, p2 = BasicPersistent::<GCed, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_126_VALUE.p() })));
            p2.assign_move(p1);
            expect_streq!(
                expected_loc.function(),
                p2.base_location_policy.location().function(),
                c"expected_loc.Function()",
                c"p2.Location().Function()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                909
            );
            expect_streq!(
                expected_loc.file_name(),
                p2.base_location_policy.location().file_name(),
                c"expected_loc.FileName()",
                c"p2.Location().FileName()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                910
            );
            expect_eq_2!(
                Ptr::to(&mut expected_loc.line()),
                Ptr::to(&mut p2.base_location_policy.location().line()),
                usize,
                usize,
                c"expected_loc.Line()",
                c"p2.Location().Line()",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                911
            );
        }
        rt::object!(
            p1 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_424_VALUE.p() })
            )
        );
        let expected_loc = p1.base_location_policy.location();
        rt::scoped!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, p2 = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_207_VALUE.p() })));
        p2.assign_move(p1);
        expect_streq!(
            expected_loc.function(),
            p2.base_location_policy.location().function(),
            c"expected_loc.Function()",
            c"p2.Location().Function()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            918
        );
        expect_streq!(
            expected_loc.file_name(),
            p2.base_location_policy.location().file_name(),
            c"expected_loc.FileName()",
            c"p2.Location().FileName()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            919
        );
        expect_eq_2!(
            Ptr::to(&mut expected_loc.line()),
            Ptr::to(&mut p2.base_location_policy.location().line()),
            usize,
            usize,
            c"expected_loc.Line()",
            c"p2.Location().Line()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            920
        );
    }
}

pub static PERSISTENT_TEST_LOCALIZED_PERSISTENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_localized_persistent_test_test_info() {
    *PERSISTENT_TEST_LOCALIZED_PERSISTENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0), c"LocalizedPersistent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 818)).0), get_type_id_persistent_test(), SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), 818), SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), 818), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPersistentTestLocalizedPersistentTest>(TestFactoryImpl::<PersistentTestLocalizedPersistentTest>::new_persistent_test_localized_persistent_test())).0).release().cast())
    };
}

impl PersistentTestLocalizedPersistentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_TEST_LOCALIZED_PERSISTENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestLocalizedPersistentTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestLocalizedPersistentTest),
    pub delete: unsafe fn(*mut PersistentTestLocalizedPersistentTest),
    pub set_up: unsafe fn(*mut PersistentTestLocalizedPersistentTest),
    pub tear_down: unsafe fn(*mut PersistentTestLocalizedPersistentTest),
    pub test_body: unsafe fn(*mut PersistentTestLocalizedPersistentTest),
    pub setup: unsafe fn(*mut PersistentTestLocalizedPersistentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_LOCALIZED_PERSISTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentTestLocalizedPersistentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentTestLocalizedPersistentTestVtable {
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
pub struct ExpectingLocationVisitor {
    pub base: RootVisitorBase,
    pub expected_loc: SourceLocation,
}

rt::derives!(ExpectingLocationVisitor, base: RootVisitorBase);

impl ExpectingLocationVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { RootVisitorBase::destroy(self); }

    #[inline]
    pub unsafe fn new(expected_location: SourceLocation) -> Self {
        let mut this = Self { base: RootVisitorBase::new(), expected_loc: expected_location };
        this.vptr = Ptr::new(rt::table!(EXPECTING_LOCATION_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_root(&self, t: Ptr<rt::c_void>, desc: TraceDescriptor, loc: SourceLocation) {
        expect_streq!(
            self.expected_loc.function(),
            loc.function(),
            c"expected_loc_.Function()",
            c"loc.Function()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            934
        );
        expect_streq!(
            self.expected_loc.file_name(),
            loc.file_name(),
            c"expected_loc_.FileName()",
            c"loc.FileName()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            935
        );
        expect_eq_2!(
            Ptr::to(&mut self.expected_loc.line()),
            Ptr::to(&mut loc.line()),
            usize,
            usize,
            c"expected_loc_.Line()",
            c"loc.Line()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            936
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectingLocationVisitorVtable {
    pub destroy: unsafe fn(*mut ExpectingLocationVisitor),
    pub delete: unsafe fn(*mut ExpectingLocationVisitor),
    pub visit_root: unsafe fn(*mut ExpectingLocationVisitor, *const rt::c_void, TraceDescriptor, usize),
    pub visit_weak_root: unsafe fn(
        *mut ExpectingLocationVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
        usize,
    ),
}

pub static EXPECTING_LOCATION_VISITOR_VTABLE: rt::Const<(rt::VTable<ExpectingLocationVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ExpectingLocationVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root: |p0, p1, p2, p3| unsafe { (*p0).visit_root(Ptr::new(p1), p2, rt::same_bytes(p3)) },
            visit_weak_root: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_weak_root(Ptr::new(p1), p2, p3, Ptr::new(p4), rt::same_bytes(p5))
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestPersistentTraceLocationTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestPersistentTraceLocationTest, base: PersistentTest);

impl PersistentTestPersistentTraceLocationTest {
    pub unsafe fn test_body(&self) {
        let gced = make_garbage_collected::<GCed>(self.get_allocation_handle());
        // Make sure that the source location is on the same line as the persistent,
        // by disabling formatting.
        // clang-format off
        // NOLINTNEXTLINE
        rt::object!(
            p = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_407_VALUE.p() })
            )
        );
        let expected_loc = SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_247_VALUE.p() });
        // clang-format on
        let visitor = ExpectingLocationVisitor::new(expected_loc);
        visitor.trace_g_ced_basic_persistent(p);
    }
}

pub static PERSISTENT_TEST_PERSISTENT_TRACE_LOCATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_persistent_trace_location_test_test_info() {
    *PERSISTENT_TEST_PERSISTENT_TRACE_LOCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0), c"PersistentTraceLocation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 945)).0), get_type_id_persistent_test(), SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), 945), SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), 945), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPersistentTestPersistentTraceLocationTest>(TestFactoryImpl::<PersistentTestPersistentTraceLocationTest>::new_persistent_test_persistent_trace_location_test())).0).release().cast())
    };
}

impl PersistentTestPersistentTraceLocationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PERSISTENT_TEST_PERSISTENT_TRACE_LOCATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestPersistentTraceLocationTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestPersistentTraceLocationTest),
    pub delete: unsafe fn(*mut PersistentTestPersistentTraceLocationTest),
    pub set_up: unsafe fn(*mut PersistentTestPersistentTraceLocationTest),
    pub tear_down: unsafe fn(*mut PersistentTestPersistentTraceLocationTest),
    pub test_body: unsafe fn(*mut PersistentTestPersistentTraceLocationTest),
    pub setup: unsafe fn(*mut PersistentTestPersistentTraceLocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_PERSISTENT_TRACE_LOCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentTestPersistentTraceLocationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentTestPersistentTraceLocationTestVtable {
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
pub struct PersistentTestEmptyPersistentConstructDestructWithoutCompleteTypeTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestEmptyPersistentConstructDestructWithoutCompleteTypeTest, base: PersistentTest);

impl PersistentTestEmptyPersistentConstructDestructWithoutCompleteTypeTest {
    pub unsafe fn test_body(&self) {
        // Test ensures that empty constructor and destructor compile without having
        // a complete type available.
        let _p1 = rt::scoped(BasicPersistent::<IncompleteType, StrongPersistentPolicy>::new(SourceLocation::current(
            source_location { __ptr: SOURCE_LOCATION_IMPL_329_VALUE.p() },
        )));
        let _p2 = rt::scoped(BasicPersistent::<IncompleteType, WeakPersistentPolicy>::new(SourceLocation::current(
            source_location { __ptr: SOURCE_LOCATION_IMPL_212_VALUE.p() },
        )));
        let _p3 = rt::scoped(BasicCrossThreadPersistent::<IncompleteType, StrongCrossThreadPersistentPolicy>::new(
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_74_VALUE.p() }),
        ));
        let _p4 = rt::scoped(BasicCrossThreadPersistent::<IncompleteType, WeakCrossThreadPersistentPolicy>::new(
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_485_VALUE.p() }),
        ));
    }
}

pub static PERSISTENT_TEST_EMPTY_PERSISTENT_CONSTRUCT_DESTRUCT_WITHOUT_COMPLETE_TYPE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_empty_persistent_construct_destruct_without_complete_type_test_test_info() {
    *PERSISTENT_TEST_EMPTY_PERSISTENT_CONSTRUCT_DESTRUCT_WITHOUT_COMPLETE_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0), c"EmptyPersistentConstructDestructWithoutCompleteType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 963)).0), get_type_id_persistent_test(), SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), 963), SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), 963), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPersistentTestEmptyPersistentConstructDestructWithoutCompleteTypeTest>(TestFactoryImpl::<PersistentTestEmptyPersistentConstructDestructWithoutCompleteTypeTest>::new_persistent_test_empty_persistent_construct_destruct_without_complete_type_test())).0).release().cast())
    };
}

impl PersistentTestEmptyPersistentConstructDestructWithoutCompleteTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PERSISTENT_TEST_EMPTY_PERSISTENT_CONSTRUCT_DESTRUCT_WITHOUT_COMPLETE_TYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestEmptyPersistentConstructDestructWithoutCompleteTypeTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestEmptyPersistentConstructDestructWithoutCompleteTypeTest),
    pub delete: unsafe fn(*mut PersistentTestEmptyPersistentConstructDestructWithoutCompleteTypeTest),
    pub set_up: unsafe fn(*mut PersistentTestEmptyPersistentConstructDestructWithoutCompleteTypeTest),
    pub tear_down: unsafe fn(*mut PersistentTestEmptyPersistentConstructDestructWithoutCompleteTypeTest),
    pub test_body: unsafe fn(*mut PersistentTestEmptyPersistentConstructDestructWithoutCompleteTypeTest),
    pub setup: unsafe fn(
        *mut PersistentTestEmptyPersistentConstructDestructWithoutCompleteTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_EMPTY_PERSISTENT_CONSTRUCT_DESTRUCT_WITHOUT_COMPLETE_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentTestEmptyPersistentConstructDestructWithoutCompleteTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentTestEmptyPersistentConstructDestructWithoutCompleteTypeTestVtable {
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
pub struct PersistentTestLockTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestLockTest, base: PersistentTest);

impl PersistentTestLockTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, weak = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_391_VALUE.p() })));
        rt::object!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, mut strong = weak.lock());
    }
}

pub static PERSISTENT_TEST_LOCK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_lock_test_test_info() {
    *PERSISTENT_TEST_LOCK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Lock".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    972,
                ))
                .0,
            ),
            get_type_id_persistent_test(),
            SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                972,
            ),
            SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                972,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPersistentTestLockTest>(TestFactoryImpl::<
                    PersistentTestLockTest,
                >::new_persistent_test_lock_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PersistentTestLockTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_TEST_LOCK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestLockTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestLockTest),
    pub delete: unsafe fn(*mut PersistentTestLockTest),
    pub set_up: unsafe fn(*mut PersistentTestLockTest),
    pub tear_down: unsafe fn(*mut PersistentTestLockTest),
    pub test_body: unsafe fn(*mut PersistentTestLockTest),
    pub setup: unsafe fn(*mut PersistentTestLockTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_LOCK_TEST_VTABLE: rt::Const<(rt::VTable<PersistentTestLockTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PersistentTestLockTestVtable {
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
pub struct TraceCounter {
    pub trace_calls: usize,
}

impl TraceCounter {
    #[inline]
    pub unsafe fn new() -> Self { Self { trace_calls: 0 } }
}

rt::forward!(TraceCounter as New: new() -> Self = Self::new);

impl TraceCounter {
    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { self.m().trace_calls = self.trace_calls.wrapping_add(1); }

    #[inline]
    pub unsafe fn trace_calls(&self) -> usize { self.trace_calls }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DestructionCounter {
    pub _empty: u8,
}

impl DestructionCounter {
    #[inline]
    pub unsafe fn destroy(&self) { *DESTRUCTOR_CALLS.p().m() = (*DESTRUCTOR_CALLS.p()).wrapping_add(1); }
}

pub static DESTRUCTOR_CALLS: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestPersistentRetainsObjectTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestPersistentRetainsObjectTest, base: PersistentTest);

impl PersistentTestPersistentRetainsObjectTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            trace_counter = BasicPersistent::<TraceCounter, StrongPersistentPolicy>::construct_trace_counter(
                make_garbage_collected::<TraceCounter>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_95_VALUE.p() })
            )
        );
        rt::object!(
            weak_trace_counter = BasicPersistent::<TraceCounter, WeakPersistentPolicy>::construct_trace_counter(
                trace_counter.get(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_463_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut trace_counter.trace_calls()),
            u32,
            usize,
            c"0u",
            c"trace_counter->trace_calls()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            1007
        );
        self.precise_gc();
        let saved_trace_count = trace_counter.trace_calls();
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_usize_u32(c"0u".p(), c"saved_trace_count".p(), Ptr::to(&mut 0), saved_trace_count.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        1010,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        self.precise_gc();
        expect_lt!(
            saved_trace_count.p(),
            Ptr::to(&mut trace_counter.trace_calls()),
            c"saved_trace_count",
            c"trace_counter->trace_calls()",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            1012
        );
        expect_true_4!(
            weak_trace_counter,
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"weak_trace_counter",
            1013
        );
    }
}

pub static PERSISTENT_TEST_PERSISTENT_RETAINS_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_test_persistent_retains_object_test_test_info() {
    *PERSISTENT_TEST_PERSISTENT_RETAINS_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0), c"PersistentRetainsObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1003)).0), get_type_id_persistent_test(), SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), 1003), SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), 1003), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPersistentTestPersistentRetainsObjectTest>(TestFactoryImpl::<PersistentTestPersistentRetainsObjectTest>::new_persistent_test_persistent_retains_object_test())).0).release().cast())
    };
}

impl PersistentTestPersistentRetainsObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PERSISTENT_TEST_PERSISTENT_RETAINS_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestPersistentRetainsObjectTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestPersistentRetainsObjectTest),
    pub delete: unsafe fn(*mut PersistentTestPersistentRetainsObjectTest),
    pub set_up: unsafe fn(*mut PersistentTestPersistentRetainsObjectTest),
    pub tear_down: unsafe fn(*mut PersistentTestPersistentRetainsObjectTest),
    pub test_body: unsafe fn(*mut PersistentTestPersistentRetainsObjectTest),
    pub setup: unsafe fn(*mut PersistentTestPersistentRetainsObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_PERSISTENT_RETAINS_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentTestPersistentRetainsObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentTestPersistentRetainsObjectTestVtable {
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
pub struct PersistentTestWeakPersistentDoesNotRetainObjectTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestWeakPersistentDoesNotRetainObjectTest, base: PersistentTest);

impl PersistentTestWeakPersistentDoesNotRetainObjectTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            weak_trace_counter = BasicPersistent::<TraceCounter, WeakPersistentPolicy>::construct_trace_counter(
                make_garbage_collected::<TraceCounter>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_589_VALUE.p() })
            )
        );
        self.precise_gc();
        expect_false_3!(
            weak_trace_counter,
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"weak_trace_counter",
            1020
        );
    }
}

pub static PERSISTENT_TEST_WEAK_PERSISTENT_DOES_NOT_RETAIN_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_persistent_test_weak_persistent_does_not_retain_object_test_test_info() {
    *PERSISTENT_TEST_WEAK_PERSISTENT_DOES_NOT_RETAIN_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakPersistentDoesNotRetainObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1016)).0), get_type_id_persistent_test(), SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), 1016), SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), 1016), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPersistentTestWeakPersistentDoesNotRetainObjectTest>(TestFactoryImpl::<PersistentTestWeakPersistentDoesNotRetainObjectTest>::new_persistent_test_weak_persistent_does_not_retain_object_test())).0).release().cast())
    };
}

impl PersistentTestWeakPersistentDoesNotRetainObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PERSISTENT_TEST_WEAK_PERSISTENT_DOES_NOT_RETAIN_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestWeakPersistentDoesNotRetainObjectTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestWeakPersistentDoesNotRetainObjectTest),
    pub delete: unsafe fn(*mut PersistentTestWeakPersistentDoesNotRetainObjectTest),
    pub set_up: unsafe fn(*mut PersistentTestWeakPersistentDoesNotRetainObjectTest),
    pub tear_down: unsafe fn(*mut PersistentTestWeakPersistentDoesNotRetainObjectTest),
    pub test_body: unsafe fn(*mut PersistentTestWeakPersistentDoesNotRetainObjectTest),
    pub setup:
        unsafe fn(*mut PersistentTestWeakPersistentDoesNotRetainObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_WEAK_PERSISTENT_DOES_NOT_RETAIN_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentTestWeakPersistentDoesNotRetainObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentTestWeakPersistentDoesNotRetainObjectTestVtable {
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
pub struct PersistentTestObjectReclaimedAfterClearedPersistentTest {
    pub base: PersistentTest,
}

rt::derives!(PersistentTestObjectReclaimedAfterClearedPersistentTest, base: PersistentTest);

impl PersistentTestObjectReclaimedAfterClearedPersistentTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(BasicPersistent<DestructionCounter, WeakPersistentPolicy>, weak_finalized = BasicPersistent::<DestructionCounter, WeakPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_537_VALUE.p() })));
        {
            *DESTRUCTOR_CALLS.p().m() = 0;
            rt::object!(
                finalized =
                    BasicPersistent::<DestructionCounter, StrongPersistentPolicy>::construct_destruction_counter(
                        make_garbage_collected::<DestructionCounter>(self.get_allocation_handle()),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_127_VALUE.p() })
                    )
            );
            weak_finalized.assign_2(finalized.get());
            expect_eq!(
                Ptr::to(&mut 0),
                DESTRUCTOR_CALLS.p(),
                u32,
                usize,
                c"0u",
                c"DestructionCounter::destructor_calls_",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                1030
            );
            self.precise_gc();
            expect_eq!(
                Ptr::to(&mut 0),
                DESTRUCTOR_CALLS.p(),
                u32,
                usize,
                c"0u",
                c"DestructionCounter::destructor_calls_",
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                1032
            );
            expect_true_4!(
                weak_finalized.p(),
                c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
                c"weak_finalized",
                1034
            );
        }
        self.precise_gc();
        expect_eq!(
            Ptr::to(&mut 1),
            DESTRUCTOR_CALLS.p(),
            u32,
            usize,
            c"1u",
            c"DestructionCounter::destructor_calls_",
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            1037
        );
        expect_false_3!(
            weak_finalized.p(),
            c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc",
            c"weak_finalized",
            1038
        );
    }
}

pub static PERSISTENT_TEST_OBJECT_RECLAIMED_AFTER_CLEARED_PERSISTENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_persistent_test_object_reclaimed_after_cleared_persistent_test_test_info() {
    *PERSISTENT_TEST_OBJECT_RECLAIMED_AFTER_CLEARED_PERSISTENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PersistentTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectReclaimedAfterClearedPersistent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1023)).0), get_type_id_persistent_test(), SuiteApiResolver::<PersistentTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), 1023), SuiteApiResolver::<PersistentTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), 1023), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPersistentTestObjectReclaimedAfterClearedPersistentTest>(TestFactoryImpl::<PersistentTestObjectReclaimedAfterClearedPersistentTest>::new_persistent_test_object_reclaimed_after_cleared_persistent_test())).0).release().cast())
    };
}

impl PersistentTestObjectReclaimedAfterClearedPersistentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PERSISTENT_TEST_OBJECT_RECLAIMED_AFTER_CLEARED_PERSISTENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentTestObjectReclaimedAfterClearedPersistentTestVtable {
    pub destroy: unsafe fn(*mut PersistentTestObjectReclaimedAfterClearedPersistentTest),
    pub delete: unsafe fn(*mut PersistentTestObjectReclaimedAfterClearedPersistentTest),
    pub set_up: unsafe fn(*mut PersistentTestObjectReclaimedAfterClearedPersistentTest),
    pub tear_down: unsafe fn(*mut PersistentTestObjectReclaimedAfterClearedPersistentTest),
    pub test_body: unsafe fn(*mut PersistentTestObjectReclaimedAfterClearedPersistentTest),
    pub setup:
        unsafe fn(*mut PersistentTestObjectReclaimedAfterClearedPersistentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_TEST_OBJECT_RECLAIMED_AFTER_CLEARED_PERSISTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentTestObjectReclaimedAfterClearedPersistentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentTestObjectReclaimedAfterClearedPersistentTestVtable {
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
pub struct PersistentAccessOnBackgroundThread {
    pub base: Thread,
    pub raw_gced: Ptr<rt::c_void>,
}

rt::derives!(PersistentAccessOnBackgroundThread, base: Thread);

impl PersistentAccessOnBackgroundThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, raw_gced: Ptr<GCed>) {
        Thread::construct(
            self,
            Ptr::to(&mut ThreadOptions::with_name(c"PersistentAccessOnBackgroundThread".p(), (2 * MB) as i32)),
        );
        self.m().vptr = Ptr::new(rt::table!(PERSISTENT_ACCESS_ON_BACKGROUND_THREAD_VTABLE));
        self.m().raw_gced = raw_gced.cast();
    }

    #[inline]
    pub unsafe fn run(&self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(Ptr::new(rt::EMPTY.as_ptr())));
                    !DeathTest::create(
                        c"Persistent<GCed> gced(static_cast<GCed*>(raw_gced_))".p(),
                        t,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        1052,
                        gtest_dt.p(),
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                rt::object!(
                                    gced = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                                        self.raw_gced.cast(),
                                        SourceLocation::current(source_location {
                                            __ptr: SOURCE_LOCATION_IMPL_579_VALUE.p()
                                        })
                                    )
                                );
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(),
                        1052,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentAccessOnBackgroundThreadVtable {
    pub destroy: unsafe fn(*mut PersistentAccessOnBackgroundThread),
    pub delete: unsafe fn(*mut PersistentAccessOnBackgroundThread),
    pub run: unsafe fn(*mut PersistentAccessOnBackgroundThread),
    pub notify_started_and_dispatch: unsafe fn(*mut PersistentAccessOnBackgroundThread),
    pub dispatch: unsafe fn(*mut PersistentAccessOnBackgroundThread),
}

impl rt::Destroy for PersistentAccessOnBackgroundThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut PersistentAccessOnBackgroundThread) {
        PersistentAccessOnBackgroundThread::destroy(&*this)
    }
}

pub static PERSISTENT_ACCESS_ON_BACKGROUND_THREAD_VTABLE: rt::Const<(
    rt::VTable<PersistentAccessOnBackgroundThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentAccessOnBackgroundThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentDeathTestCheckCreationThreadTest {
    pub base: PersistentDeathTest,
}

rt::derives!(PersistentDeathTestCheckCreationThreadTest, base: PersistentDeathTest);

impl PersistentDeathTestCheckCreationThreadTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            thread = PersistentAccessOnBackgroundThread::construct(make_garbage_collected::<GCed>(
                self.get_allocation_handle()
            ))
        );
        check!(thread.start_synchronously(), c"thread.StartSynchronously()");
        thread.join();
    }
}

pub static PERSISTENT_DEATH_TEST_CHECK_CREATION_THREAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_death_test_check_creation_thread_test_test_info() {
    *PERSISTENT_DEATH_TEST_CHECK_CREATION_THREAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PersistentDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckCreationThread".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1061)).0), get_type_id_persistent_death_test(), SuiteApiResolver::<PersistentDeathTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), 1061), SuiteApiResolver::<PersistentDeathTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/persistent-family-unittest.cc".p(), 1061), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPersistentDeathTestCheckCreationThreadTest>(TestFactoryImpl::<PersistentDeathTestCheckCreationThreadTest>::new_persistent_death_test_check_creation_thread_test())).0).release().cast())
    };
}

impl PersistentDeathTestCheckCreationThreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PersistentDeathTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PERSISTENT_DEATH_TEST_CHECK_CREATION_THREAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PersistentDeathTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentDeathTestCheckCreationThreadTestVtable {
    pub destroy: unsafe fn(*mut PersistentDeathTestCheckCreationThreadTest),
    pub delete: unsafe fn(*mut PersistentDeathTestCheckCreationThreadTest),
    pub set_up: unsafe fn(*mut PersistentDeathTestCheckCreationThreadTest),
    pub tear_down: unsafe fn(*mut PersistentDeathTestCheckCreationThreadTest),
    pub test_body: unsafe fn(*mut PersistentDeathTestCheckCreationThreadTest),
    pub setup: unsafe fn(*mut PersistentDeathTestCheckCreationThreadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_DEATH_TEST_CHECK_CREATION_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentDeathTestCheckCreationThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentDeathTestCheckCreationThreadTestVtable {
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
