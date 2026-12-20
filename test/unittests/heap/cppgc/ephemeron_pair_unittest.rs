// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/ephemeron-pair-unittest.cc

use crate::include::cppgc::common::embedder_stack_state;
use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::heap::{heap_marking_type, heap_sweeping_type};
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::member::{
    BasicMember_GCed_673e, BasicMember_GCed_78d7, BasicMember_Mixin_c8b2, BasicMember_Mixin_e394,
};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::visitor::{EphemeronPair, Visitor};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_ad17_bad17, make_unique_T_712, unique_ptr_1967, unique_ptr_4613, unique_ptr_675c, unique_ptr_7b19,
    unique_ptr_Marker, unique_ptr_aaf0, unique_ptr_aeda, unique_ptr_d820, unique_ptr_dd94, unique_ptr_f4ba,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_Marker_0;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{MarkingConfig, collection_type, marking_config_is_forced_gc};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marker::MarkerBase;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_24cf, MakeGarbageCollected_6685, MakeGarbageCollected_9c10,
    MakeGarbageCollected_EphemeronHolder_ebd0, MakeGarbageCollected_EphemeronHolder_f744,
    MakeGarbageCollected_EphemeronHolder_ff0d, MakeGarbageCollected_KeyWithCallback_Lambda,
    cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_fedf9,
    cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_14e4a,
};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_1d2ad, __Cr_source_location___impl_value_2fe85,
    __Cr_source_location___impl_value_39bd1, __Cr_source_location___impl_value_3d302,
    __Cr_source_location___impl_value_47116, __Cr_source_location___impl_value_59fdf,
    __Cr_source_location___impl_value_5a75e, __Cr_source_location___impl_value_c54a9,
    __Cr_source_location___impl_value_de139, __Cr_source_location___impl_value_f28e4,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_EphemeronPairTest, GetTypeId_TestWithHeap,
};
use crate::test_::unittests::heap::cppgc::tests::{TestWithHeap, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, CmpHelperNE_void_ptr_ref, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronHolder {
    pub ephemeron_pair_: EphemeronPair<GCed, GCed>,
}

impl EphemeronHolder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, key: *mut GCed, value: *mut GCed) {
        EphemeronPair::<GCed, GCed>::ctor(&raw mut (*this).ephemeron_pair_, key, value);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_GCed_GCed(visitor, &raw const (*this).ephemeron_pair_);
    }

    #[inline]
    pub unsafe fn ephemeron_pair(this: *const Self) -> *const EphemeronPair<GCed, GCed> {
        &raw const (*this).ephemeron_pair_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest {
    pub base: TestWithHeap,
    pub marker_: unique_ptr_Marker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest_vtable {
    pub destroy: unsafe fn(*mut EphemeronPairTest),
    pub delete: unsafe fn(*mut EphemeronPairTest),
    pub SetUp: unsafe fn(*mut EphemeronPairTest),
    pub TearDown: unsafe fn(*mut EphemeronPairTest),
    pub TestBody: unsafe fn(*mut EphemeronPairTest),
    pub Setup: unsafe fn(*mut EphemeronPairTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EphemeronPairTest_VTABLE: rt::Const<(rt::VTable<EphemeronPairTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EphemeronPairTest_vtable {
            destroy: EphemeronPairTest::dtor,
            delete: |p0| unsafe {
                EphemeronPairTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl EphemeronPairTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const EphemeronPairTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).marker_ = unique_ptr_Marker::new_157();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const EphemeronPairTest_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_Marker::__Cr_dtor_11564(&raw mut (*this).marker_);
        TestWithHeap::dtor(this as *mut TestWithHeap);
    }

    pub const IncrementalPreciseMarkingConfig: MarkingConfig = MarkingConfig {
        collection_type: collection_type::kMajor,
        stack_state: embedder_stack_state::kNoHeapPointers,
        marking_type: heap_marking_type::kIncremental,
        is_forced_gc: marking_config_is_forced_gc::kNotForced,
    };

    #[inline]
    pub unsafe fn FinishSteps(this: *mut Self) { while !Self::SingleStep(this) {} }

    #[inline]
    pub unsafe fn FinishMarking(this: *mut Self) {
        MarkerBase::FinishMarking((*this).marker_.op_arrow() as *mut MarkerBase, embedder_stack_state::kNoHeapPointers);
        // Pretend do finish sweeping as StatsCollector verifies that Notify*
        // methods are called in the right order.
        StatsCollector::NotifySweepingCompleted(
            HeapBase::stats_collector(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                this as *const TestWithHeap,
            )) as *mut HeapBase),
            heap_sweeping_type::kIncremental,
        );
    }

    #[inline]
    pub unsafe fn InitializeMarker(this: *mut Self, heap: *mut HeapBase, platform: *mut Platform) {
        unique_ptr_Marker::op_assign_unique_ptr_Marker_ref(
            &raw mut (*this).marker_,
            &mut rt::scoped(make_unique_Marker_0(heap, platform, Self::IncrementalPreciseMarkingConfig)).0,
        );
        MarkerBase::StartMarking((*this).marker_.op_arrow() as *mut MarkerBase);
    }

    #[inline]
    pub unsafe fn SingleStep(this: *mut Self) -> bool {
        MarkerBase::IncrementalMarkingStepForTesting(
            (*this).marker_.op_arrow() as *mut MarkerBase,
            embedder_stack_state::kNoHeapPointers,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test {
    pub base: EphemeronPairTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test_vtable {
    pub destroy: unsafe fn(*mut EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test),
    pub delete: unsafe fn(*mut EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test),
    pub SetUp: unsafe fn(*mut EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test),
    pub TearDown: unsafe fn(*mut EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test),
    pub TestBody: unsafe fn(*mut EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test),
    pub Setup:
        unsafe fn(*mut EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test_vtable {
        destroy: EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test::dtor,
        delete: |p0| unsafe {
            EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EphemeronPairTest::ctor(this as *mut EphemeronPairTest);
        *(this as *mut *const rt::Table) =
            &raw const EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut key = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_14e4a(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let mut value = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_14e4a(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        rt::local!(holder, BasicPersistent<EphemeronHolder, StrongPersistentPolicy>);
        BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::ctor_EphemeronHolder_ptr(
            holder,
            MakeGarbageCollected_EphemeronHolder_ebd0(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                &raw mut key,
                &raw mut value,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_39bd1.p() }),
        );
        let _holder = rt::guard(holder);
        HeapObjectHeader::TryMarkAtomic(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(key as *mut rt::c_void));
        EphemeronPairTest::InitializeMarker(
            this as *mut EphemeronPairTest,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
        );
        EphemeronPairTest::FinishMarking(this as *mut EphemeronPairTest);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(value as *mut rt::c_void),
                )),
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
                            __data_: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        86,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(value).IsMarked()".as_ptr(),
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

pub static EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test_test_info_() {
    *EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4613);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EphemeronPairTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ValueMarkedWhenKeyIsMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            GetTypeId_EphemeronPairTest(),
            SuiteApiResolver::<EphemeronPairTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<EphemeronPairTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                78,
            ),
            unique_ptr_4613::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test>>(
                    TestFactoryImpl::<EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test>::internal_new_15d2a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EphemeronPairTest_ValueMarkedWhenKeyIsMarked_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EphemeronPairTest::dtor(this as *mut EphemeronPairTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test {
    pub base: EphemeronPairTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test_vtable {
    pub destroy: unsafe fn(*mut EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test),
    pub delete: unsafe fn(*mut EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test),
    pub SetUp: unsafe fn(*mut EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test),
    pub TearDown: unsafe fn(*mut EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test),
    pub TestBody: unsafe fn(*mut EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test),
    pub Setup: unsafe fn(
        *mut EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test_vtable {
        destroy: EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test::dtor,
        delete: |p0| unsafe {
            EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EphemeronPairTest::ctor(this as *mut EphemeronPairTest);
        *(this as *mut *const rt::Table) =
            &raw const EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut key = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_14e4a(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let mut value = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_14e4a(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        rt::local!(holder, BasicPersistent<EphemeronHolder, StrongPersistentPolicy>);
        BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::ctor_EphemeronHolder_ptr(
            holder,
            MakeGarbageCollected_EphemeronHolder_ebd0(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                &raw mut key,
                &raw mut value,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3d302.p() }),
        );
        let _holder = rt::guard(holder);
        EphemeronPairTest::InitializeMarker(
            this as *mut EphemeronPairTest,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
        );
        EphemeronPairTest::FinishMarking(this as *mut EphemeronPairTest);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(key as *mut rt::c_void),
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
                            __data_: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        96,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(key).IsMarked()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(value as *mut rt::c_void),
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
                            __data_: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        97,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(value).IsMarked()".as_ptr(),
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

pub static EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test_test_info_() {
    *EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aeda);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EphemeronPairTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ValueNotMarkedWhenKeyIsNotMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            GetTypeId_EphemeronPairTest(),
            SuiteApiResolver::<EphemeronPairTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<EphemeronPairTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                89,
            ),
            unique_ptr_aeda::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test>>(
                    TestFactoryImpl::<EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test>::internal_new_038c8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EphemeronPairTest_ValueNotMarkedWhenKeyIsNotMarked_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EphemeronPairTest::dtor(this as *mut EphemeronPairTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest_ValueNotMarkedBeforeKey_Test {
    pub base: EphemeronPairTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest_ValueNotMarkedBeforeKey_Test_vtable {
    pub destroy: unsafe fn(*mut EphemeronPairTest_ValueNotMarkedBeforeKey_Test),
    pub delete: unsafe fn(*mut EphemeronPairTest_ValueNotMarkedBeforeKey_Test),
    pub SetUp: unsafe fn(*mut EphemeronPairTest_ValueNotMarkedBeforeKey_Test),
    pub TearDown: unsafe fn(*mut EphemeronPairTest_ValueNotMarkedBeforeKey_Test),
    pub TestBody: unsafe fn(*mut EphemeronPairTest_ValueNotMarkedBeforeKey_Test),
    pub Setup:
        unsafe fn(*mut EphemeronPairTest_ValueNotMarkedBeforeKey_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EphemeronPairTest_ValueNotMarkedBeforeKey_Test_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairTest_ValueNotMarkedBeforeKey_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EphemeronPairTest_ValueNotMarkedBeforeKey_Test_vtable {
        destroy: EphemeronPairTest_ValueNotMarkedBeforeKey_Test::dtor,
        delete: |p0| unsafe {
            EphemeronPairTest_ValueNotMarkedBeforeKey_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EphemeronPairTest_ValueNotMarkedBeforeKey_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EphemeronPairTest_ValueNotMarkedBeforeKey_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EphemeronPairTest::ctor(this as *mut EphemeronPairTest);
        *(this as *mut *const rt::Table) =
            &raw const EphemeronPairTest_ValueNotMarkedBeforeKey_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut key = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_14e4a(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let mut value = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_14e4a(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        rt::local!(holder, BasicPersistent<EphemeronHolder, StrongPersistentPolicy>);
        BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::ctor_EphemeronHolder_ptr(
            holder,
            MakeGarbageCollected_EphemeronHolder_ebd0(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                &raw mut key,
                &raw mut value,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2fe85.p() }),
        );
        let _holder = rt::guard(holder);
        EphemeronPairTest::InitializeMarker(
            this as *mut EphemeronPairTest,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
        );
        EphemeronPairTest::FinishSteps(this as *mut EphemeronPairTest);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(value as *mut rt::c_void),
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
                            __data_: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        107,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(value).IsMarked()".as_ptr(),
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
        HeapObjectHeader::TryMarkAtomic(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(key as *mut rt::c_void));
        EphemeronPairTest::FinishMarking(this as *mut EphemeronPairTest);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(value as *mut rt::c_void),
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
                            __data_: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        110,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(value).IsMarked()".as_ptr(),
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
    }
}

pub static EphemeronPairTest_ValueNotMarkedBeforeKey_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EphemeronPairTest_ValueNotMarkedBeforeKey_Test_test_info_() {
    *EphemeronPairTest_ValueNotMarkedBeforeKey_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_675c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EphemeronPairTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ValueNotMarkedBeforeKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            GetTypeId_EphemeronPairTest(),
            SuiteApiResolver::<EphemeronPairTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver::<EphemeronPairTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                100,
            ),
            unique_ptr_675c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EphemeronPairTest_ValueNotMarkedBeforeKey_Test>>(
                    TestFactoryImpl::<EphemeronPairTest_ValueNotMarkedBeforeKey_Test>::internal_new_78c8c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EphemeronPairTest_ValueNotMarkedBeforeKey_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EphemeronPairTest::dtor(this as *mut EphemeronPairTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest_TraceEphemeronDispatch_Test {
    pub base: EphemeronPairTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest_TraceEphemeronDispatch_Test_vtable {
    pub destroy: unsafe fn(*mut EphemeronPairTest_TraceEphemeronDispatch_Test),
    pub delete: unsafe fn(*mut EphemeronPairTest_TraceEphemeronDispatch_Test),
    pub SetUp: unsafe fn(*mut EphemeronPairTest_TraceEphemeronDispatch_Test),
    pub TearDown: unsafe fn(*mut EphemeronPairTest_TraceEphemeronDispatch_Test),
    pub TestBody: unsafe fn(*mut EphemeronPairTest_TraceEphemeronDispatch_Test),
    pub Setup: unsafe fn(*mut EphemeronPairTest_TraceEphemeronDispatch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EphemeronPairTest_TraceEphemeronDispatch_Test_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairTest_TraceEphemeronDispatch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EphemeronPairTest_TraceEphemeronDispatch_Test_vtable {
        destroy: EphemeronPairTest_TraceEphemeronDispatch_Test::dtor,
        delete: |p0| unsafe {
            EphemeronPairTest_TraceEphemeronDispatch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EphemeronPairTest_TraceEphemeronDispatch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EphemeronPairTest_TraceEphemeronDispatch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EphemeronPairTest::ctor(this as *mut EphemeronPairTest);
        *(this as *mut *const rt::Table) =
            &raw const EphemeronPairTest_TraceEphemeronDispatch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut key = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_14e4a(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let mut value = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_14e4a(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        rt::local!(holder, BasicPersistent<EphemeronHolder, StrongPersistentPolicy>);
        BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::ctor_EphemeronHolder_ptr(
            holder,
            MakeGarbageCollected_EphemeronHolder_ebd0(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                &raw mut key,
                &raw mut value,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_59fdf.p() }),
        );
        let _holder = rt::guard(holder);
        HeapObjectHeader::TryMarkAtomic(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(key as *mut rt::c_void));
        EphemeronPairTest::InitializeMarker(
            this as *mut EphemeronPairTest,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
        );
        EphemeronPairTest::FinishMarking(this as *mut EphemeronPairTest);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(value as *mut rt::c_void),
                )),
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
                            __data_: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        121,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(value).IsMarked()".as_ptr(),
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

pub static EphemeronPairTest_TraceEphemeronDispatch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EphemeronPairTest_TraceEphemeronDispatch_Test_test_info_() {
    *EphemeronPairTest_TraceEphemeronDispatch_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aaf0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EphemeronPairTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TraceEphemeronDispatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    113,
                );
                t_2.live()
            },
            GetTypeId_EphemeronPairTest(),
            SuiteApiResolver::<EphemeronPairTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver::<EphemeronPairTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                113,
            ),
            unique_ptr_aaf0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EphemeronPairTest_TraceEphemeronDispatch_Test>>(
                    TestFactoryImpl::<EphemeronPairTest_TraceEphemeronDispatch_Test>::internal_new_643cc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EphemeronPairTest_TraceEphemeronDispatch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EphemeronPairTest::dtor(this as *mut EphemeronPairTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest_EmptyValue_Test {
    pub base: EphemeronPairTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest_EmptyValue_Test_vtable {
    pub destroy: unsafe fn(*mut EphemeronPairTest_EmptyValue_Test),
    pub delete: unsafe fn(*mut EphemeronPairTest_EmptyValue_Test),
    pub SetUp: unsafe fn(*mut EphemeronPairTest_EmptyValue_Test),
    pub TearDown: unsafe fn(*mut EphemeronPairTest_EmptyValue_Test),
    pub TestBody: unsafe fn(*mut EphemeronPairTest_EmptyValue_Test),
    pub Setup: unsafe fn(*mut EphemeronPairTest_EmptyValue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EphemeronPairTest_EmptyValue_Test_VTABLE: rt::Const<
    (rt::VTable<EphemeronPairTest_EmptyValue_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EphemeronPairTest_EmptyValue_Test_vtable {
        destroy: EphemeronPairTest_EmptyValue_Test::dtor,
        delete: |p0| unsafe {
            EphemeronPairTest_EmptyValue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EphemeronPairTest_EmptyValue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EphemeronPairTest_EmptyValue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EphemeronPairTest::ctor(this as *mut EphemeronPairTest);
        *(this as *mut *const rt::Table) =
            &raw const EphemeronPairTest_EmptyValue_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut key = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_14e4a(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        rt::local!(holder, BasicPersistent<EphemeronHolder, StrongPersistentPolicy>);
        BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::ctor_EphemeronHolder_ptr(
            holder,
            MakeGarbageCollected_EphemeronHolder_f744(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                &raw mut key,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5a75e.p() }),
        );
        let _holder = rt::guard(holder);
        HeapObjectHeader::TryMarkAtomic(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(key as *mut rt::c_void));
        EphemeronPairTest::InitializeMarker(
            this as *mut EphemeronPairTest,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
        );
        EphemeronPairTest::FinishMarking(this as *mut EphemeronPairTest);
    }
}

pub static EphemeronPairTest_EmptyValue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EphemeronPairTest_EmptyValue_Test_test_info_() {
    *EphemeronPairTest_EmptyValue_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7b19);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EphemeronPairTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            GetTypeId_EphemeronPairTest(),
            SuiteApiResolver::<EphemeronPairTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<EphemeronPairTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                124,
            ),
            unique_ptr_7b19::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EphemeronPairTest_EmptyValue_Test>>(TestFactoryImpl::<
                    EphemeronPairTest_EmptyValue_Test,
                >::internal_new_a2db6(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EphemeronPairTest_EmptyValue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EphemeronPairTest::dtor(this as *mut EphemeronPairTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest_EmptyKey_Test {
    pub base: EphemeronPairTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest_EmptyKey_Test_vtable {
    pub destroy: unsafe fn(*mut EphemeronPairTest_EmptyKey_Test),
    pub delete: unsafe fn(*mut EphemeronPairTest_EmptyKey_Test),
    pub SetUp: unsafe fn(*mut EphemeronPairTest_EmptyKey_Test),
    pub TearDown: unsafe fn(*mut EphemeronPairTest_EmptyKey_Test),
    pub TestBody: unsafe fn(*mut EphemeronPairTest_EmptyKey_Test),
    pub Setup: unsafe fn(*mut EphemeronPairTest_EmptyKey_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EphemeronPairTest_EmptyKey_Test_VTABLE: rt::Const<(rt::VTable<EphemeronPairTest_EmptyKey_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EphemeronPairTest_EmptyKey_Test_vtable {
            destroy: EphemeronPairTest_EmptyKey_Test::dtor,
            delete: |p0| unsafe {
                EphemeronPairTest_EmptyKey_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: EphemeronPairTest_EmptyKey_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl EphemeronPairTest_EmptyKey_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EphemeronPairTest::ctor(this as *mut EphemeronPairTest);
        *(this as *mut *const rt::Table) =
            &raw const EphemeronPairTest_EmptyKey_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut value = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_14e4a(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        rt::local!(holder, BasicPersistent<EphemeronHolder, StrongPersistentPolicy>);
        BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::ctor_EphemeronHolder_ptr(
            holder,
            MakeGarbageCollected_EphemeronHolder_ff0d(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                &mut std::ptr::null_mut::<rt::c_void>(),
                &raw mut value,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c54a9.p() }),
        );
        let _holder = rt::guard(holder);
        EphemeronPairTest::InitializeMarker(
            this as *mut EphemeronPairTest,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
        );
        EphemeronPairTest::FinishMarking(this as *mut EphemeronPairTest);
        // Key is not alive and value should thus not be held alive.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(value as *mut rt::c_void),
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
                            __data_: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        140,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(value).IsMarked()".as_ptr(),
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

pub static EphemeronPairTest_EmptyKey_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EphemeronPairTest_EmptyKey_Test_test_info_() {
    *EphemeronPairTest_EmptyKey_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f4ba);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EphemeronPairTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    133,
                );
                t_2.live()
            },
            GetTypeId_EphemeronPairTest(),
            SuiteApiResolver::<EphemeronPairTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                133,
            ),
            SuiteApiResolver::<EphemeronPairTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                133,
            ),
            unique_ptr_f4ba::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EphemeronPairTest_EmptyKey_Test>>(TestFactoryImpl::<
                    EphemeronPairTest_EmptyKey_Test,
                >::internal_new_85b96(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EphemeronPairTest_EmptyKey_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EphemeronPairTest::dtor(this as *mut EphemeronPairTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test_vtable {
    pub destroy: unsafe fn(*mut EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test),
    pub delete: unsafe fn(*mut EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test),
    pub SetUp: unsafe fn(*mut EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test),
    pub TearDown: unsafe fn(*mut EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test),
    pub TestBody: unsafe fn(*mut EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test),
    pub Setup: unsafe fn(
        *mut EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test_vtable {
        destroy: EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test::dtor,
        delete: |p0| unsafe {
            EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) =
            &raw const EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut key = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_14e4a(
            TestWithHeap::GetAllocationHandle(this as *const TestWithHeap),
        );
        let mut value = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_14e4a(
            TestWithHeap::GetAllocationHandle(this as *const TestWithHeap),
        );
        rt::local!(holder, BasicPersistent<EphemeronHolder, StrongPersistentPolicy>);
        BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::ctor_EphemeronHolder_ptr(
            holder,
            MakeGarbageCollected_EphemeronHolder_ebd0(
                TestWithHeap::GetAllocationHandle(this as *const TestWithHeap),
                &raw mut key,
                &raw mut value,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1d2ad.p() }),
        );
        let _holder = rt::guard(holder);
        // The precise GC will not find the `key` anywhere and thus clear the
        // ephemeron.
        TestWithHeap::PreciseGC(this as *mut TestWithHeap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<GCed>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"holder->ephemeron_pair().value.Get()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                BasicMember_GCed_78d7::internal_Get_const_8bca7(
                    &raw const (*EphemeronHolder::ephemeron_pair(BasicPersistent::<
                        EphemeronHolder,
                        StrongPersistentPolicy,
                    >::op_arrow(holder)))
                    .value,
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
                        c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                        153,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<GCed>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"holder->ephemeron_pair().key.Get()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                BasicMember_GCed_673e::internal_Get_const_8bca7(
                    &raw const (*EphemeronHolder::ephemeron_pair(BasicPersistent::<
                        EphemeronHolder,
                        StrongPersistentPolicy,
                    >::op_arrow(holder)))
                    .key,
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
                        c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test_test_info_() {
    *EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ad17_bad17);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EphemeronPairGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EphemeronPairKeyAndValueAreCleared".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    145,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeap(),
            SuiteApiResolver::<TestWithHeap>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                145,
            ),
            SuiteApiResolver::<TestWithHeap>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                145,
            ),
            __Cr_unique_ptr_ad17_bad17::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test>,
                >(TestFactoryImpl::<
                    EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test,
                >::internal_new_54c0b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EphemeronPairGCTest_EphemeronPairKeyAndValueAreCleared_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }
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
}

pub static Mixin_VTABLE: rt::Const<(rt::VTable<Mixin_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Mixin_vtable { Trace: Mixin::Trace },
},));

impl Mixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.base.vptr = &raw const Mixin_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherMixin_vtable {
    pub Trace: unsafe fn(*const OtherMixin, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherMixin {
    pub base: GarbageCollectedMixin,
}

pub static OtherMixin_VTABLE: rt::Const<(rt::VTable<OtherMixin_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OtherMixin_vtable { Trace: OtherMixin::Trace },
},));

impl OtherMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.base.vptr = &raw const OtherMixin_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin_vtable {
    pub Trace: unsafe fn(*const GCedWithMixin, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin {
    pub base_OtherMixin: OtherMixin,
    pub base_Mixin: Mixin,
}

pub static GCedWithMixin_VTABLE: rt::Const<(rt::VTable<GCedWithMixin_vtable>, rt::VTable<Mixin_vtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: GCedWithMixin_vtable { Trace: GCedWithMixin::Trace },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(GCedWithMixin, base_Mixin) as isize),
            type_info: std::ptr::null(),
            slots: Mixin_vtable {
                Trace: |p0, p1| unsafe {
                    GCedWithMixin::Trace(
                        (p0 as *const u8).sub(offset_of!(GCedWithMixin, base_Mixin)) as *const GCedWithMixin,
                        p1,
                    )
                },
            },
        },
    ));

impl GCedWithMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base_OtherMixin: OtherMixin::new(), base_Mixin: Mixin::new() };
        this.base_OtherMixin.base.vptr = &raw const GCedWithMixin_VTABLE.0.0.slots as *const rt::Table;
        this.base_Mixin.base.vptr = &raw const GCedWithMixin_VTABLE.0.1.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronHolderWithMixins {
    pub ephemeron_pair_: EphemeronPair<Mixin, Mixin>,
}

impl EphemeronHolderWithMixins {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, key: *mut Mixin, value: *mut Mixin) {
        EphemeronPair::<Mixin, Mixin>::ctor(&raw mut (*this).ephemeron_pair_, key, value);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_Mixin_Mixin(visitor, &raw const (*this).ephemeron_pair_);
    }

    #[inline]
    pub unsafe fn ephemeron_pair(this: *const Self) -> *const EphemeronPair<Mixin, Mixin> {
        &raw const (*this).ephemeron_pair_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest_EphemeronPairWithMixinKey_Test {
    pub base: EphemeronPairTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest_EphemeronPairWithMixinKey_Test_vtable {
    pub destroy: unsafe fn(*mut EphemeronPairTest_EphemeronPairWithMixinKey_Test),
    pub delete: unsafe fn(*mut EphemeronPairTest_EphemeronPairWithMixinKey_Test),
    pub SetUp: unsafe fn(*mut EphemeronPairTest_EphemeronPairWithMixinKey_Test),
    pub TearDown: unsafe fn(*mut EphemeronPairTest_EphemeronPairWithMixinKey_Test),
    pub TestBody: unsafe fn(*mut EphemeronPairTest_EphemeronPairWithMixinKey_Test),
    pub Setup:
        unsafe fn(*mut EphemeronPairTest_EphemeronPairWithMixinKey_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EphemeronPairTest_EphemeronPairWithMixinKey_Test_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairTest_EphemeronPairWithMixinKey_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EphemeronPairTest_EphemeronPairWithMixinKey_Test_vtable {
        destroy: EphemeronPairTest_EphemeronPairWithMixinKey_Test::dtor,
        delete: |p0| unsafe {
            EphemeronPairTest_EphemeronPairWithMixinKey_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EphemeronPairTest_EphemeronPairWithMixinKey_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EphemeronPairTest_EphemeronPairWithMixinKey_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EphemeronPairTest::ctor(this as *mut EphemeronPairTest);
        *(this as *mut *const rt::Table) =
            &raw const EphemeronPairTest_EphemeronPairWithMixinKey_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut key = cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_fedf9(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let mut value = cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_fedf9(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        rt::local!(holder, BasicPersistent<EphemeronHolderWithMixins, StrongPersistentPolicy>);
        BasicPersistent::<EphemeronHolderWithMixins, StrongPersistentPolicy>::ctor_EphemeronHolderWithMixins_ptr(
            holder,
            MakeGarbageCollected_9c10(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                &raw mut key,
                &raw mut value,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_de139.p() }),
        );
        let _holder = rt::guard(holder);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_void_ptr_ref::<Mixin>(
                &raw mut gtest_ar,
                c"static_cast<void*>(key)".as_ptr(),
                c"holder->ephemeron_pair().key.Get()".as_ptr(),
                &(key as *mut rt::c_void),
                &BasicMember_Mixin_e394::internal_Get_const_8bca7(
                    &raw const (*EphemeronHolderWithMixins::ephemeron_pair(BasicPersistent::<
                        EphemeronHolderWithMixins,
                        StrongPersistentPolicy,
                    >::op_arrow(holder)))
                    .key,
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
                        c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                        204,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_void_ptr_ref::<Mixin>(
                &raw mut gtest_ar,
                c"static_cast<void*>(value)".as_ptr(),
                c"holder->ephemeron_pair().value.Get()".as_ptr(),
                &(value as *mut rt::c_void),
                &BasicMember_Mixin_c8b2::internal_Get_const_8bca7(
                    &raw const (*EphemeronHolderWithMixins::ephemeron_pair(BasicPersistent::<
                        EphemeronHolderWithMixins,
                        StrongPersistentPolicy,
                    >::op_arrow(holder)))
                    .value,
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
                        c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        EphemeronPairTest::InitializeMarker(
            this as *mut EphemeronPairTest,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
        );
        EphemeronPairTest::FinishSteps(this as *mut EphemeronPairTest);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(value as *mut rt::c_void),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        208,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(value).IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::TryMarkAtomic(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(key as *mut rt::c_void),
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
                            __data_: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        209,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(key).TryMarkAtomic()".as_ptr(),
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
        EphemeronPairTest::FinishMarking(this as *mut EphemeronPairTest);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(value as *mut rt::c_void),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        211,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(value).IsMarked()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
    }
}

pub static EphemeronPairTest_EphemeronPairWithMixinKey_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EphemeronPairTest_EphemeronPairWithMixinKey_Test_test_info_() {
    *EphemeronPairTest_EphemeronPairWithMixinKey_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d820);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EphemeronPairTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EphemeronPairWithMixinKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    196,
                );
                t_2.live()
            },
            GetTypeId_EphemeronPairTest(),
            SuiteApiResolver::<EphemeronPairTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                196,
            ),
            SuiteApiResolver::<EphemeronPairTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                196,
            ),
            unique_ptr_d820::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EphemeronPairTest_EphemeronPairWithMixinKey_Test>>(
                    TestFactoryImpl::<EphemeronPairTest_EphemeronPairWithMixinKey_Test>::internal_new_d3178(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EphemeronPairTest_EphemeronPairWithMixinKey_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EphemeronPairTest::dtor(this as *mut EphemeronPairTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test {
    pub base: EphemeronPairTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test_vtable {
    pub destroy: unsafe fn(*mut EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test),
    pub delete: unsafe fn(*mut EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test),
    pub SetUp: unsafe fn(*mut EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test),
    pub TearDown: unsafe fn(*mut EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test),
    pub TestBody: unsafe fn(*mut EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test),
    pub Setup: unsafe fn(
        *mut EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test_vtable {
        destroy: EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test::dtor,
        delete: |p0| unsafe {
            EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EphemeronPairTest::ctor(this as *mut EphemeronPairTest);
        *(this as *mut *const rt::Table) =
            &raw const EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut key = cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_fedf9(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        rt::local!(holder, BasicPersistent<EphemeronHolderWithMixins, StrongPersistentPolicy>);
        BasicPersistent::<EphemeronHolderWithMixins, StrongPersistentPolicy>::ctor_EphemeronHolderWithMixins_ptr(
            holder,
            MakeGarbageCollected_6685(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                &raw mut key,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_47116.p() }),
        );
        let _holder = rt::guard(holder);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_void_ptr_ref::<Mixin>(
                &raw mut gtest_ar,
                c"static_cast<void*>(key)".as_ptr(),
                c"holder->ephemeron_pair().key.Get()".as_ptr(),
                &(key as *mut rt::c_void),
                &BasicMember_Mixin_e394::internal_Get_const_8bca7(
                    &raw const (*EphemeronHolderWithMixins::ephemeron_pair(BasicPersistent::<
                        EphemeronHolderWithMixins,
                        StrongPersistentPolicy,
                    >::op_arrow(holder)))
                    .key,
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
                        c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::TryMarkAtomic(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(key as *mut rt::c_void),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        221,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(key).TryMarkAtomic()".as_ptr(),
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
        EphemeronPairTest::InitializeMarker(
            this as *mut EphemeronPairTest,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
        );
        EphemeronPairTest::FinishSteps(this as *mut EphemeronPairTest);
        EphemeronPairTest::FinishMarking(this as *mut EphemeronPairTest);
    }
}

pub static EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test_test_info_() {
    *EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd94);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EphemeronPairTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EphemeronPairWithEmptyMixinValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    214,
                );
                t_2.live()
            },
            GetTypeId_EphemeronPairTest(),
            SuiteApiResolver::<EphemeronPairTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                214,
            ),
            SuiteApiResolver::<EphemeronPairTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                214,
            ),
            unique_ptr_dd94::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test>>(
                    TestFactoryImpl::<EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test>::internal_new_6e77a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EphemeronPairTest_EphemeronPairWithEmptyMixinValue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EphemeronPairTest::dtor(this as *mut EphemeronPairTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyWithCallback {
    pub _empty: u8,
}

impl KeyWithCallback {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        callback: EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test_TestBody_Lambda,
    ) {
        EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test_TestBody_Lambda::call(&raw const callback, this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronHolderForKeyWithCallback {
    pub ephemeron_pair_: EphemeronPair<KeyWithCallback, GCed>,
}

impl EphemeronHolderForKeyWithCallback {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, key: *mut KeyWithCallback, value: *mut GCed) {
        EphemeronPair::<KeyWithCallback, GCed>::ctor(&raw mut (*this).ephemeron_pair_, key, value);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_KeyWithCallback_GCed(visitor, &raw const (*this).ephemeron_pair_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test {
    pub base: EphemeronPairTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test_vtable {
    pub destroy: unsafe fn(*mut EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test),
    pub delete: unsafe fn(*mut EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test),
    pub SetUp: unsafe fn(*mut EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test),
    pub TearDown: unsafe fn(*mut EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test),
    pub TestBody: unsafe fn(*mut EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test),
    pub Setup: unsafe fn(
        *mut EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test_vtable {
        destroy: EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test::dtor,
        delete: |p0| unsafe {
            EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EphemeronPairTest::ctor(this as *mut EphemeronPairTest);
        *(this as *mut *const rt::Table) =
            &raw const EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let value = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_14e4a(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        let mut holder = BasicPersistent::<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy>::new(
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f28e4.p() }),
        );
        let _holder = rt::guard(&raw mut holder);
        EphemeronPairTest::InitializeMarker(
            this as *mut EphemeronPairTest,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
        );
        EphemeronPairTest::FinishSteps(this as *mut EphemeronPairTest);
        MakeGarbageCollected_KeyWithCallback_Lambda(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &mut EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test_TestBody_Lambda {
                this_: this,
                holder: &raw mut holder,
                value,
            },
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(value as *mut rt::c_void),
                )),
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
                            __data_: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        269,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(value).IsMarked()".as_ptr(),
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

pub static EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test_test_info_() {
    *EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1967);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EphemeronPairTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EphemeronPairWithKeyInConstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    251,
                );
                t_2.live()
            },
            GetTypeId_EphemeronPairTest(),
            SuiteApiResolver::<EphemeronPairTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                251,
            ),
            SuiteApiResolver::<EphemeronPairTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                251,
            ),
            unique_ptr_1967::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test>,
                >(TestFactoryImpl::<
                    EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test,
                >::internal_new_11f9e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EphemeronPairTest::dtor(this as *mut EphemeronPairTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test_TestBody_Lambda {
    pub this_: *mut EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test,
    pub holder: *mut BasicPersistent<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy>,
    pub value: *mut GCed,
}

impl EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut thiz: *mut KeyWithCallback) {
        // The test doesn't use conservative stack scanning to retain key to
        // avoid retaining value as a side effect.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::TryMarkAtomic(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(thiz as *mut rt::c_void),
                )),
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
                            __data_: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        260,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(thiz).TryMarkAtomic()".as_ptr(),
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
        BasicPersistent::<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy>::op_assign_EphemeronHolderForKeyWithCallback_ptr((*this).holder, MakeGarbageCollected_24cf(TestWithHeap::GetAllocationHandle(&raw const (*(*this).this_).base.base), &raw mut thiz, &raw const (*this).value));
        // Finishing marking at this point will leave an ephemeron pair
        // reachable where the key is still in construction. The GC needs to
        // mark the value for such pairs as live in the atomic pause as they key
        // is considered live.
        EphemeronPairTest::FinishMarking((*this).this_ as *mut EphemeronPairTest);
    }
}
