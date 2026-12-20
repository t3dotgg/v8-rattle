// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/marker-unittest.cc

use crate::include::cppgc::common::{EmbedderStackState, embedder_stack_state};
use crate::include::cppgc::heap::{heap_marking_type, heap_sweeping_type};
use crate::include::cppgc::internal::pointer_policies::{StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::member::{BasicMember_GCedWithCallback_146f, BasicMember_GCed_ddf7, BasicMember_GCed_f324};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::sentinel_pointer::{kSentinelPointer, kSentinelPointer_};
use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::include::cppgc::visitor::{EphemeronPair, Visitor};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3040_c3040, __Cr_unique_ptr_3ac8_13ac8, __Cr_unique_ptr_cb75_7cb75,
    __Cr_unique_ptr_e415_660dac770318e415, make_unique_T_712, unique_ptr_04e1, unique_ptr_0d61, unique_ptr_2cdd,
    unique_ptr_4798, unique_ptr_49f7, unique_ptr_7aa0, unique_ptr_80ec, unique_ptr_864c, unique_ptr_8f6e,
    unique_ptr_9096, unique_ptr_9c24, unique_ptr_Marker, unique_ptr_MarkerBase, unique_ptr_bac6, unique_ptr_bb06,
    unique_ptr_c203, unique_ptr_const_void_ptr, unique_ptr_eda9,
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
use crate::src::heap::cppgc_internal::marker::{Marker, MarkerBase};
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_GCedWithCallback_Lambda_GCed_ptr, MakeGarbageCollected_SimpleObject,
    MakeGarbageCollected_d757,
    cppgc_MakeGarbageCollected_GCedWithCallback_Lambda_AllocationHandle_ref_Lambda_ref_336_cc86e,
    cppgc_MakeGarbageCollected_GCedWithCallback_Lambda_AllocationHandle_ref_Lambda_ref_336_db24f,
    cppgc_MakeGarbageCollected_GCedWithCallback_Lambda_AllocationHandle_ref_Lambda_ref_336_f8b9d,
    cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f,
    cppgc_MakeGarbageCollected_Holder_AllocationHandle_ref_336_cb21a,
};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_01c12, __Cr_source_location___impl_value_149a6,
    __Cr_source_location___impl_value_23a7c, __Cr_source_location___impl_value_35ba3,
    __Cr_source_location___impl_value_391d7, __Cr_source_location___impl_value_3c785,
    __Cr_source_location___impl_value_3d8a2, __Cr_source_location___impl_value_657d4,
    __Cr_source_location___impl_value_6a413, __Cr_source_location___impl_value_6bacc,
    __Cr_source_location___impl_value_74785, __Cr_source_location___impl_value_869ec,
    __Cr_source_location___impl_value_8f9a3, __Cr_source_location___impl_value_91ced,
    __Cr_source_location___impl_value_a02bc, __Cr_source_location___impl_value_bad13,
    __Cr_source_location___impl_value_da6d5, __Cr_source_location___impl_value_db89a,
    __Cr_source_location___impl_value_e630e, __Cr_source_location___impl_value_f85e1,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_IncrementalMarkingTest, GetTypeId_MarkerTest,
};
use crate::test_::unittests::heap::cppgc::tests::{TestWithHeap, TestWithPlatform};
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
pub struct MarkerTest {
    pub base: TestWithHeap,
    pub marker_: unique_ptr_Marker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_vtable {
    pub destroy: unsafe fn(*mut MarkerTest),
    pub delete: unsafe fn(*mut MarkerTest),
    pub SetUp: unsafe fn(*mut MarkerTest),
    pub TearDown: unsafe fn(*mut MarkerTest),
    pub TestBody: unsafe fn(*mut MarkerTest),
    pub Setup: unsafe fn(*mut MarkerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkerTest_VTABLE: rt::Const<(rt::VTable<MarkerTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTest_vtable {
        destroy: MarkerTest::dtor,
        delete: |p0| unsafe {
            MarkerTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const MarkerTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).marker_ = unique_ptr_Marker::new_157();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const MarkerTest_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_Marker::__Cr_dtor_11564(&raw mut (*this).marker_);
        TestWithHeap::dtor(this as *mut TestWithHeap);
    }

    #[inline]
    pub unsafe fn DoMarking(this: *mut Self, stack_state: EmbedderStackState) {
        let config = MarkingConfig {
            collection_type: collection_type::kMajor,
            stack_state,
            marking_type: heap_marking_type::kIncremental,
            is_forced_gc: marking_config_is_forced_gc::kNotForced,
        };
        let heap = Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap));
        Self::InitializeMarker(
            this,
            heap as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base)).0.get()).base.base,
            config,
        );
        MarkerBase::FinishMarking((*this).marker_.op_arrow() as *mut MarkerBase, stack_state);
        // Pretend do finish sweeping as StatsCollector verifies that Notify*
        // methods are called in the right order.
        StatsCollector::NotifySweepingCompleted(
            HeapBase::stats_collector(heap as *mut HeapBase),
            heap_sweeping_type::kAtomic,
        );
    }

    #[inline]
    pub unsafe fn InitializeMarker(
        this: *mut Self,
        heap: *mut HeapBase,
        platform: *mut Platform,
        config: MarkingConfig,
    ) {
        unique_ptr_Marker::op_assign_unique_ptr_Marker_ref(
            &raw mut (*this).marker_,
            &mut rt::scoped(make_unique_Marker_0(heap, platform, config)).0,
        );
        MarkerBase::StartMarking((*this).marker_.op_arrow() as *mut MarkerBase);
    }

    #[inline]
    pub unsafe fn marker(this: *const Self) -> *mut Marker { (*this).marker_.get() }

    #[inline]
    pub unsafe fn ResetMarker(this: *mut Self) {
        unique_ptr_Marker::reset_Marker_ptr(&raw mut (*this).marker_, std::ptr::null_mut::<Marker>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub child_: BasicMember_GCed_ddf7,
    pub weak_child_: BasicMember_GCed_f324,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            child_: BasicMember_GCed_ddf7::internal_new_0c6a5(),
            weak_child_: BasicMember_GCed_f324::internal_new_0c6a5(),
        }
    }

    #[inline]
    pub unsafe fn SetChild(this: *mut Self, child: *mut Self) {
        BasicMember_GCed_ddf7::internal_op_assign_T_b2b1d(&raw mut (*this).child_, child);
    }

    #[inline]
    pub unsafe fn SetWeakChild(this: *mut Self, child: *mut Self) {
        BasicMember_GCed_f324::internal_op_assign_T_b2b1d(&raw mut (*this).weak_child_, child);
    }

    #[inline]
    pub unsafe fn child(this: *const Self) -> *mut Self {
        BasicMember_GCed_ddf7::internal_Get_const_8bca7(&raw const (*this).child_)
    }

    #[inline]
    pub unsafe fn weak_child(this: *const Self) -> *mut Self {
        BasicMember_GCed_f324::internal_Get_const_8bca7(&raw const (*this).weak_child_)
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_GCed_BasicMember_GCed_ddf7_ref(visitor, &raw const (*this).child_);
        Visitor::Trace_GCed_BasicMember_GCed_f324_ref(visitor, &raw const (*this).weak_child_);
    }
}

#[inline(never)]
pub unsafe fn access_GCed_ptr(t: *const *mut GCed) -> *mut GCed { rt::load_volatile::<*mut GCed>(t) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_PersistentIsMarked_Test {
    pub base: MarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_PersistentIsMarked_Test_vtable {
    pub destroy: unsafe fn(*mut MarkerTest_PersistentIsMarked_Test),
    pub delete: unsafe fn(*mut MarkerTest_PersistentIsMarked_Test),
    pub SetUp: unsafe fn(*mut MarkerTest_PersistentIsMarked_Test),
    pub TearDown: unsafe fn(*mut MarkerTest_PersistentIsMarked_Test),
    pub TestBody: unsafe fn(*mut MarkerTest_PersistentIsMarked_Test),
    pub Setup: unsafe fn(*mut MarkerTest_PersistentIsMarked_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkerTest_PersistentIsMarked_Test_VTABLE: rt::Const<(
    rt::VTable<MarkerTest_PersistentIsMarked_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTest_PersistentIsMarked_Test_vtable {
        destroy: MarkerTest_PersistentIsMarked_Test::dtor,
        delete: |p0| unsafe {
            MarkerTest_PersistentIsMarked_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkerTest_PersistentIsMarked_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkerTest_PersistentIsMarked_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkerTest::ctor(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkerTest_PersistentIsMarked_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(object, BasicPersistent<GCed, StrongPersistentPolicy>);
        BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_225d6(
            object,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3d8a2.p() }),
        );
        let _object = rt::guard(object);
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
            BasicPersistent::<GCed, StrongPersistentPolicy>::to_GCed_ptr(object) as *mut rt::c_void,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        79,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        MarkerTest::DoMarking(this as *mut MarkerTest, embedder_stack_state::kNoHeapPointers);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        81,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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

pub static MarkerTest_PersistentIsMarked_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkerTest_PersistentIsMarked_Test_test_info_() {
    *MarkerTest_PersistentIsMarked_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bac6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PersistentIsMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    76,
                );
                t_2.live()
            },
            GetTypeId_MarkerTest(),
            SuiteApiResolver::<MarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                76,
            ),
            SuiteApiResolver::<MarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                76,
            ),
            unique_ptr_bac6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkerTest_PersistentIsMarked_Test>>(TestFactoryImpl::<
                    MarkerTest_PersistentIsMarked_Test,
                >::internal_new_673fa(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTest_PersistentIsMarked_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkerTest::dtor(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_ReachableMemberIsMarked_Test {
    pub base: MarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_ReachableMemberIsMarked_Test_vtable {
    pub destroy: unsafe fn(*mut MarkerTest_ReachableMemberIsMarked_Test),
    pub delete: unsafe fn(*mut MarkerTest_ReachableMemberIsMarked_Test),
    pub SetUp: unsafe fn(*mut MarkerTest_ReachableMemberIsMarked_Test),
    pub TearDown: unsafe fn(*mut MarkerTest_ReachableMemberIsMarked_Test),
    pub TestBody: unsafe fn(*mut MarkerTest_ReachableMemberIsMarked_Test),
    pub Setup: unsafe fn(*mut MarkerTest_ReachableMemberIsMarked_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkerTest_ReachableMemberIsMarked_Test_VTABLE: rt::Const<(
    rt::VTable<MarkerTest_ReachableMemberIsMarked_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTest_ReachableMemberIsMarked_Test_vtable {
        destroy: MarkerTest_ReachableMemberIsMarked_Test::dtor,
        delete: |p0| unsafe {
            MarkerTest_ReachableMemberIsMarked_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkerTest_ReachableMemberIsMarked_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkerTest_ReachableMemberIsMarked_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkerTest::ctor(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkerTest_ReachableMemberIsMarked_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(parent, BasicPersistent<GCed, StrongPersistentPolicy>);
        BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_225d6(
            parent,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_869ec.p() }),
        );
        let _parent = rt::guard(parent);
        GCed::SetChild(
            BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(parent),
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
        );
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(GCed::child(BasicPersistent::<
            GCed,
            StrongPersistentPolicy,
        >::op_arrow(parent))
            as *mut rt::c_void);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        88,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        MarkerTest::DoMarking(this as *mut MarkerTest, embedder_stack_state::kNoHeapPointers);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        90,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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

pub static MarkerTest_ReachableMemberIsMarked_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkerTest_ReachableMemberIsMarked_Test_test_info_() {
    *MarkerTest_ReachableMemberIsMarked_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_bb06);
            <basic_string<i8>>::ctor_0(t_1.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ReachableMemberIsMarked".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        84,
                    );
                    t_2.live()
                },
                GetTypeId_MarkerTest(),
                SuiteApiResolver::<MarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                    c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                    84,
                ),
                SuiteApiResolver::<MarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                    c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                    84,
                ),
                unique_ptr_bb06::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkerTest_ReachableMemberIsMarked_Test>>(
                        TestFactoryImpl::<MarkerTest_ReachableMemberIsMarked_Test>::internal_new_cf23e(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl MarkerTest_ReachableMemberIsMarked_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkerTest::dtor(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_UnreachableMemberIsNotMarked_Test {
    pub base: MarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_UnreachableMemberIsNotMarked_Test_vtable {
    pub destroy: unsafe fn(*mut MarkerTest_UnreachableMemberIsNotMarked_Test),
    pub delete: unsafe fn(*mut MarkerTest_UnreachableMemberIsNotMarked_Test),
    pub SetUp: unsafe fn(*mut MarkerTest_UnreachableMemberIsNotMarked_Test),
    pub TearDown: unsafe fn(*mut MarkerTest_UnreachableMemberIsNotMarked_Test),
    pub TestBody: unsafe fn(*mut MarkerTest_UnreachableMemberIsNotMarked_Test),
    pub Setup: unsafe fn(*mut MarkerTest_UnreachableMemberIsNotMarked_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkerTest_UnreachableMemberIsNotMarked_Test_VTABLE: rt::Const<(
    rt::VTable<MarkerTest_UnreachableMemberIsNotMarked_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTest_UnreachableMemberIsNotMarked_Test_vtable {
        destroy: MarkerTest_UnreachableMemberIsNotMarked_Test::dtor,
        delete: |p0| unsafe {
            MarkerTest_UnreachableMemberIsNotMarked_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkerTest_UnreachableMemberIsNotMarked_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkerTest_UnreachableMemberIsNotMarked_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkerTest::ctor(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkerTest_UnreachableMemberIsNotMarked_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(object, BasicMember_GCed_ddf7);
        BasicMember_GCed_ddf7::internal_ctor_T_5f805(
            object,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
        );
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
            BasicMember_GCed_ddf7::to_GCed_ptr(object) as *mut rt::c_void
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        96,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        MarkerTest::DoMarking(this as *mut MarkerTest, embedder_stack_state::kNoHeapPointers);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        98,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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

pub static MarkerTest_UnreachableMemberIsNotMarked_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkerTest_UnreachableMemberIsNotMarked_Test_test_info_() {
    *MarkerTest_UnreachableMemberIsNotMarked_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2cdd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnreachableMemberIsNotMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    93,
                );
                t_2.live()
            },
            GetTypeId_MarkerTest(),
            SuiteApiResolver::<MarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                93,
            ),
            SuiteApiResolver::<MarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                93,
            ),
            unique_ptr_2cdd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkerTest_UnreachableMemberIsNotMarked_Test>>(
                    TestFactoryImpl::<MarkerTest_UnreachableMemberIsNotMarked_Test>::internal_new_b6cd8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTest_UnreachableMemberIsNotMarked_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkerTest::dtor(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_ObjectReachableFromStackIsMarked_Test {
    pub base: MarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_ObjectReachableFromStackIsMarked_Test_vtable {
    pub destroy: unsafe fn(*mut MarkerTest_ObjectReachableFromStackIsMarked_Test),
    pub delete: unsafe fn(*mut MarkerTest_ObjectReachableFromStackIsMarked_Test),
    pub SetUp: unsafe fn(*mut MarkerTest_ObjectReachableFromStackIsMarked_Test),
    pub TearDown: unsafe fn(*mut MarkerTest_ObjectReachableFromStackIsMarked_Test),
    pub TestBody: unsafe fn(*mut MarkerTest_ObjectReachableFromStackIsMarked_Test),
    pub Setup:
        unsafe fn(*mut MarkerTest_ObjectReachableFromStackIsMarked_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkerTest_ObjectReachableFromStackIsMarked_Test_VTABLE: rt::Const<(
    rt::VTable<MarkerTest_ObjectReachableFromStackIsMarked_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTest_ObjectReachableFromStackIsMarked_Test_vtable {
        destroy: MarkerTest_ObjectReachableFromStackIsMarked_Test::dtor,
        delete: |p0| unsafe {
            MarkerTest_ObjectReachableFromStackIsMarked_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkerTest_ObjectReachableFromStackIsMarked_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkerTest_ObjectReachableFromStackIsMarked_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkerTest::ctor(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkerTest_ObjectReachableFromStackIsMarked_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object as *mut rt::c_void),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        103,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(object).IsMarked()".as_ptr(),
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
        MarkerTest::DoMarking(this as *mut MarkerTest, embedder_stack_state::kMayContainHeapPointers);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object as *mut rt::c_void),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        105,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(object).IsMarked()".as_ptr(),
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
        access_GCed_ptr(&raw const object);
    }
}

pub static MarkerTest_ObjectReachableFromStackIsMarked_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkerTest_ObjectReachableFromStackIsMarked_Test_test_info_() {
    *MarkerTest_ObjectReachableFromStackIsMarked_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_80ec);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectReachableFromStackIsMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            GetTypeId_MarkerTest(),
            SuiteApiResolver::<MarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<MarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                101,
            ),
            unique_ptr_80ec::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkerTest_ObjectReachableFromStackIsMarked_Test>>(
                    TestFactoryImpl::<MarkerTest_ObjectReachableFromStackIsMarked_Test>::internal_new_e8985(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTest_ObjectReachableFromStackIsMarked_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkerTest::dtor(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test {
    pub base: MarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test),
    pub delete: unsafe fn(*mut MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test),
    pub SetUp: unsafe fn(*mut MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test),
    pub TearDown: unsafe fn(*mut MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test),
    pub TestBody: unsafe fn(*mut MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test),
    pub Setup: unsafe fn(
        *mut MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test_VTABLE: rt::Const<(
    rt::VTable<MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test_vtable {
        destroy: MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test::dtor,
        delete: |p0| unsafe {
            MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkerTest::ctor(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object as *mut rt::c_void);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        112,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        MarkerTest::DoMarking(this as *mut MarkerTest, embedder_stack_state::kNoHeapPointers);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        114,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        access_GCed_ptr(&raw const object);
    }
}

pub static MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test_test_info_() {
    *MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4798);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            GetTypeId_MarkerTest(),
            SuiteApiResolver::<MarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<MarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                109,
            ),
            unique_ptr_4798::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test>,
                >(TestFactoryImpl::<
                    MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test,
                >::internal_new_ad531());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTest_ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkerTest::dtor(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test {
    pub base: MarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test_vtable {
    pub destroy: unsafe fn(*mut MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test),
    pub delete: unsafe fn(*mut MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test),
    pub SetUp: unsafe fn(*mut MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test),
    pub TearDown: unsafe fn(*mut MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test),
    pub TestBody: unsafe fn(*mut MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test),
    pub Setup: unsafe fn(
        *mut MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test_VTABLE: rt::Const<(
    rt::VTable<MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test_vtable {
        destroy: MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test::dtor,
        delete: |p0| unsafe {
            MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkerTest::ctor(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::local!(weak_object, BasicPersistent<GCed, WeakPersistentPolicy>);
            BasicPersistent::<GCed, WeakPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_873df(
                weak_object,
                cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                    &raw const (*this).base.base,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_db89a.p() }),
            );
            let _weak_object = rt::guard(weak_object);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_161_f3a39::<GCed, WeakPersistentPolicy>(
                        weak_object,
                    ),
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
                                __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            122,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak_object".as_ptr(),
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
            MarkerTest::DoMarking(this as *mut MarkerTest, embedder_stack_state::kNoHeapPointers);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_161_f3a39::<GCed, WeakPersistentPolicy>(
                        weak_object,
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
                                __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            124,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak_object".as_ptr(),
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
        {
            rt::local!(parent, BasicPersistent<GCed, StrongPersistentPolicy>);
            BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_225d6(
                parent,
                cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                    &raw const (*this).base.base,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_23a7c.p() }),
            );
            let _parent = rt::guard(parent);
            GCed::SetWeakChild(
                BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(parent),
                cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                    &raw const (*this).base.base,
                )),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_168_6fdf1::<GCed>(GCed::weak_child(
                        BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(parent),
                    )),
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
                                __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            129,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_12.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"parent->weak_child()".as_ptr(),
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
            MarkerTest::DoMarking(this as *mut MarkerTest, embedder_stack_state::kNoHeapPointers);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_168_6fdf1::<GCed>(GCed::weak_child(
                        BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(parent),
                    )),
                    expected_result: false,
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
                                __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            131,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_16.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"parent->weak_child()".as_ptr(),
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
}

pub static MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test_test_info_() {
    *MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eda9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakReferenceToUnreachableObjectIsCleared".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    118,
                );
                t_2.live()
            },
            GetTypeId_MarkerTest(),
            SuiteApiResolver::<MarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                118,
            ),
            SuiteApiResolver::<MarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                118,
            ),
            unique_ptr_eda9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test>,
                >(TestFactoryImpl::<
                    MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test,
                >::internal_new_653ef());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTest_WeakReferenceToUnreachableObjectIsCleared_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkerTest::dtor(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test {
    pub base: MarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test_vtable {
    pub destroy: unsafe fn(*mut MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test),
    pub delete: unsafe fn(*mut MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test),
    pub SetUp: unsafe fn(*mut MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test),
    pub TearDown: unsafe fn(*mut MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test),
    pub TestBody: unsafe fn(*mut MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test),
    pub Setup: unsafe fn(
        *mut MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test_VTABLE: rt::Const<(
    rt::VTable<MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test_vtable {
        destroy: MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test::dtor,
        delete: |p0| unsafe {
            MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkerTest::ctor(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Reachable from Persistent
        {
            rt::local!(object, BasicPersistent<GCed, StrongPersistentPolicy>);
            BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_225d6(
                object,
                cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                    &raw const (*this).base.base,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_149a6.p() }),
            );
            let _object = rt::guard(object);
            rt::local!(weak_object, BasicPersistent<GCed, WeakPersistentPolicy>);
            BasicPersistent::<GCed, WeakPersistentPolicy>::ctor_GCed_2f9e(
                weak_object,
                object,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_74785.p() }),
            );
            let _weak_object = rt::guard(weak_object);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_161_f3a39::<GCed, WeakPersistentPolicy>(
                        weak_object,
                    ),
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
                                __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            140,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak_object".as_ptr(),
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
            MarkerTest::DoMarking(this as *mut MarkerTest, embedder_stack_state::kNoHeapPointers);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_161_f3a39::<GCed, WeakPersistentPolicy>(
                        weak_object,
                    ),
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
                                __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            142,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak_object".as_ptr(),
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
        {
            rt::local!(object, BasicPersistent<GCed, StrongPersistentPolicy>);
            BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_225d6(
                object,
                cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                    &raw const (*this).base.base,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6a413.p() }),
            );
            let _object_2 = rt::guard(object);
            rt::local!(parent, BasicPersistent<GCed, StrongPersistentPolicy>);
            BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_225d6(
                parent,
                cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                    &raw const (*this).base.base,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8f9a3.p() }),
            );
            let _parent = rt::guard(parent);
            GCed::SetWeakChild(
                BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(parent),
                BasicPersistent::<GCed, StrongPersistentPolicy>::to_GCed_ptr(object),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_168_6fdf1::<GCed>(GCed::weak_child(
                        BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(parent),
                    )),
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
                                __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            148,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_12.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"parent->weak_child()".as_ptr(),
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
            MarkerTest::DoMarking(this as *mut MarkerTest, embedder_stack_state::kNoHeapPointers);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_168_6fdf1::<GCed>(GCed::weak_child(
                        BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(parent),
                    )),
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
                                __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            150,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_16.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"parent->weak_child()".as_ptr(),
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
        }
        // Reachable from Member
        {
            rt::local!(parent, BasicPersistent<GCed, StrongPersistentPolicy>);
            BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_225d6(
                parent,
                cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                    &raw const (*this).base.base,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_657d4.p() }),
            );
            let _parent_2 = rt::guard(parent);
            rt::local!(weak_object, BasicPersistent<GCed, WeakPersistentPolicy>);
            BasicPersistent::<GCed, WeakPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_873df(
                weak_object,
                cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                    &raw const (*this).base.base,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e630e.p() }),
            );
            let _weak_object_2 = rt::guard(weak_object);
            GCed::SetChild(
                BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(parent),
                BasicPersistent::<GCed, WeakPersistentPolicy>::to_GCed_ptr(weak_object),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_161_f3a39::<GCed, WeakPersistentPolicy>(
                        weak_object,
                    ),
                    expected_result: true,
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
                                __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            158,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_20.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak_object".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_20.live()
                            }),
                        );
                        AssertHelper::op_assign(t_19.live(), a_18);
                    }
                }
            }
            MarkerTest::DoMarking(this as *mut MarkerTest, embedder_stack_state::kNoHeapPointers);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_161_f3a39::<GCed, WeakPersistentPolicy>(
                        weak_object,
                    ),
                    expected_result: true,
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
                                __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            160,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_24.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak_object".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_24.live()
                            }),
                        );
                        AssertHelper::op_assign(t_23.live(), a_22);
                    }
                }
            }
        }
        {
            rt::local!(parent, BasicPersistent<GCed, StrongPersistentPolicy>);
            BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_225d6(
                parent,
                cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                    &raw const (*this).base.base,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a02bc.p() }),
            );
            let _parent_3 = rt::guard(parent);
            GCed::SetChild(
                BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(parent),
                cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                    &raw const (*this).base.base,
                )),
            );
            GCed::SetWeakChild(
                BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(parent),
                GCed::child(BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(parent)),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_168_6fdf1::<GCed>(GCed::weak_child(
                        BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(parent),
                    )),
                    expected_result: true,
                };
                let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_28, basic_string<i8>);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            166,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_28.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"parent->weak_child()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_28.live()
                            }),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
            MarkerTest::DoMarking(this as *mut MarkerTest, embedder_stack_state::kNoHeapPointers);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_168_6fdf1::<GCed>(GCed::weak_child(
                        BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(parent),
                    )),
                    expected_result: true,
                };
                let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_29, Message);
                        rt::temp!(t_32, basic_string<i8>);
                        rt::temp!(t_31, AssertHelper);
                        Message::ctor(t_29.p());
                        let a_30 = t_29.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_31.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            168,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_32.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"parent->weak_child()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_32.live()
                            }),
                        );
                        AssertHelper::op_assign(t_31.live(), a_30);
                    }
                }
            }
        }
        // Reachable from stack
        {
            let object = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            );
            rt::local!(weak_object, BasicPersistent<GCed, WeakPersistentPolicy>);
            BasicPersistent::<GCed, WeakPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_873df(
                weak_object,
                object,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_391d7.p() }),
            );
            let _weak_object_3 = rt::guard(weak_object);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_161_f3a39::<GCed, WeakPersistentPolicy>(
                        weak_object,
                    ),
                    expected_result: true,
                };
                let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_33, Message);
                        rt::temp!(t_36, basic_string<i8>);
                        rt::temp!(t_35, AssertHelper);
                        Message::ctor(t_33.p());
                        let a_34 = t_33.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_35.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            174,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_36.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak_object".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_36.live()
                            }),
                        );
                        AssertHelper::op_assign(t_35.live(), a_34);
                    }
                }
            }
            MarkerTest::DoMarking(this as *mut MarkerTest, embedder_stack_state::kMayContainHeapPointers);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_161_f3a39::<GCed, WeakPersistentPolicy>(
                        weak_object,
                    ),
                    expected_result: true,
                };
                let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_37, Message);
                        rt::temp!(t_40, basic_string<i8>);
                        rt::temp!(t_39, AssertHelper);
                        Message::ctor(t_37.p());
                        let a_38 = t_37.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_39.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            176,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_40.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak_object".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_40.live()
                            }),
                        );
                        AssertHelper::op_assign(t_39.live(), a_38);
                    }
                }
            }
            access_GCed_ptr(&raw const object);
        }
        {
            let object = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            );
            rt::local!(parent, BasicPersistent<GCed, StrongPersistentPolicy>);
            BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_225d6(
                parent,
                cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                    &raw const (*this).base.base,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_91ced.p() }),
            );
            let _parent_4 = rt::guard(parent);
            GCed::SetWeakChild(BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(parent), object);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_168_6fdf1::<GCed>(GCed::weak_child(
                        BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(parent),
                    )),
                    expected_result: true,
                };
                let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_41, Message);
                        rt::temp!(t_44, basic_string<i8>);
                        rt::temp!(t_43, AssertHelper);
                        Message::ctor(t_41.p());
                        let a_42 = t_41.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_43.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            183,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_44.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"parent->weak_child()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_44.live()
                            }),
                        );
                        AssertHelper::op_assign(t_43.live(), a_42);
                    }
                }
            }
            MarkerTest::DoMarking(this as *mut MarkerTest, embedder_stack_state::kMayContainHeapPointers);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_168_6fdf1::<GCed>(GCed::weak_child(
                        BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(parent),
                    )),
                    expected_result: true,
                };
                let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_45, Message);
                        rt::temp!(t_48, basic_string<i8>);
                        rt::temp!(t_47, AssertHelper);
                        Message::ctor(t_45.p());
                        let a_46 = t_45.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_47.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            185,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_48.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"parent->weak_child()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_48.live()
                            }),
                        );
                        AssertHelper::op_assign(t_47.live(), a_46);
                    }
                }
            }
            access_GCed_ptr(&raw const object);
        }
    }
}

pub static MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test_test_info_() {
    *MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_cb75_7cb75);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakReferenceToReachableObjectIsNotCleared".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    135,
                );
                t_2.live()
            },
            GetTypeId_MarkerTest(),
            SuiteApiResolver::<MarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver::<MarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                135,
            ),
            __Cr_unique_ptr_cb75_7cb75::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test>,
                >(TestFactoryImpl::<
                    MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test,
                >::internal_new_357f9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTest_WeakReferenceToReachableObjectIsNotCleared_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkerTest::dtor(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_DeepHierarchyIsMarked_Test {
    pub base: MarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_DeepHierarchyIsMarked_Test_vtable {
    pub destroy: unsafe fn(*mut MarkerTest_DeepHierarchyIsMarked_Test),
    pub delete: unsafe fn(*mut MarkerTest_DeepHierarchyIsMarked_Test),
    pub SetUp: unsafe fn(*mut MarkerTest_DeepHierarchyIsMarked_Test),
    pub TearDown: unsafe fn(*mut MarkerTest_DeepHierarchyIsMarked_Test),
    pub TestBody: unsafe fn(*mut MarkerTest_DeepHierarchyIsMarked_Test),
    pub Setup: unsafe fn(*mut MarkerTest_DeepHierarchyIsMarked_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkerTest_DeepHierarchyIsMarked_Test_VTABLE: rt::Const<(
    rt::VTable<MarkerTest_DeepHierarchyIsMarked_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTest_DeepHierarchyIsMarked_Test_vtable {
        destroy: MarkerTest_DeepHierarchyIsMarked_Test::dtor,
        delete: |p0| unsafe {
            MarkerTest_DeepHierarchyIsMarked_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkerTest_DeepHierarchyIsMarked_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkerTest_DeepHierarchyIsMarked_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkerTest::ctor(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkerTest_DeepHierarchyIsMarked_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(root, BasicPersistent<GCed, StrongPersistentPolicy>);
        BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_225d6(
            root,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_01c12.p() }),
        );
        let _root = rt::guard(root);
        let mut parent = BasicPersistent::<GCed, StrongPersistentPolicy>::to_GCed_ptr(root);
        for _ in 0..MarkerTest_DeepHierarchyIsMarked_Test_TestBody_kHierarchyDepth {
            GCed::SetChild(
                parent,
                cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                    &raw const (*this).base.base,
                )),
            );
            GCed::SetWeakChild(parent, GCed::child(parent));
            parent = GCed::child(parent);
        }
        MarkerTest::DoMarking(this as *mut MarkerTest, embedder_stack_state::kNoHeapPointers);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                        BasicPersistent::<GCed, StrongPersistentPolicy>::to_GCed_ptr(root) as *mut rt::c_void,
                    ),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        200,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(root).IsMarked()".as_ptr(),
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
        parent = BasicPersistent::<GCed, StrongPersistentPolicy>::to_GCed_ptr(root);
        for _ in 0..MarkerTest_DeepHierarchyIsMarked_Test_TestBody_kHierarchyDepth {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                        HeapObjectHeader::internal_FromObject_void_ptr_e86a1(GCed::child(parent) as *mut rt::c_void),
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
                                __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            203,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"HeapObjectHeader::FromObject(parent->child()).IsMarked()".as_ptr(),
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
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_168_6fdf1::<GCed>(GCed::weak_child(parent)),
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
                                __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size_: 50,
                                _of: std::marker::PhantomData,
                            },
                            204,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_12.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"parent->weak_child()".as_ptr(),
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
            parent = GCed::child(parent);
        }
    }
}

pub static MarkerTest_DeepHierarchyIsMarked_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkerTest_DeepHierarchyIsMarked_Test_test_info_() {
    *MarkerTest_DeepHierarchyIsMarked_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_49f7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeepHierarchyIsMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    190,
                );
                t_2.live()
            },
            GetTypeId_MarkerTest(),
            SuiteApiResolver::<MarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                190,
            ),
            SuiteApiResolver::<MarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                190,
            ),
            unique_ptr_49f7::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MarkerTest_DeepHierarchyIsMarked_Test>>(TestFactoryImpl::<
                        MarkerTest_DeepHierarchyIsMarked_Test,
                    >::internal_new_707dd(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTest_DeepHierarchyIsMarked_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkerTest::dtor(this as *mut MarkerTest); }
}

pub const MarkerTest_DeepHierarchyIsMarked_Test_TestBody_kHierarchyDepth: i32 = 10;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_NestedObjectsOnStackAreMarked_Test {
    pub base: MarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_NestedObjectsOnStackAreMarked_Test_vtable {
    pub destroy: unsafe fn(*mut MarkerTest_NestedObjectsOnStackAreMarked_Test),
    pub delete: unsafe fn(*mut MarkerTest_NestedObjectsOnStackAreMarked_Test),
    pub SetUp: unsafe fn(*mut MarkerTest_NestedObjectsOnStackAreMarked_Test),
    pub TearDown: unsafe fn(*mut MarkerTest_NestedObjectsOnStackAreMarked_Test),
    pub TestBody: unsafe fn(*mut MarkerTest_NestedObjectsOnStackAreMarked_Test),
    pub Setup: unsafe fn(*mut MarkerTest_NestedObjectsOnStackAreMarked_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkerTest_NestedObjectsOnStackAreMarked_Test_VTABLE: rt::Const<(
    rt::VTable<MarkerTest_NestedObjectsOnStackAreMarked_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTest_NestedObjectsOnStackAreMarked_Test_vtable {
        destroy: MarkerTest_NestedObjectsOnStackAreMarked_Test::dtor,
        delete: |p0| unsafe {
            MarkerTest_NestedObjectsOnStackAreMarked_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkerTest_NestedObjectsOnStackAreMarked_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkerTest_NestedObjectsOnStackAreMarked_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkerTest::ctor(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkerTest_NestedObjectsOnStackAreMarked_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let root = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        GCed::SetChild(
            root,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
        );
        GCed::SetChild(
            GCed::child(root),
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
        );
        MarkerTest::DoMarking(this as *mut MarkerTest, embedder_stack_state::kMayContainHeapPointers);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(root as *mut rt::c_void),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        214,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(root).IsMarked()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(GCed::child(root) as *mut rt::c_void),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        215,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(root->child()).IsMarked()".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                        GCed::child(GCed::child(root)) as *mut rt::c_void
                    ),
                )),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        216,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(root->child()->child()).IsMarked()".as_ptr(),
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
    }
}

pub static MarkerTest_NestedObjectsOnStackAreMarked_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkerTest_NestedObjectsOnStackAreMarked_Test_test_info_() {
    *MarkerTest_NestedObjectsOnStackAreMarked_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9096);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NestedObjectsOnStackAreMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    209,
                );
                t_2.live()
            },
            GetTypeId_MarkerTest(),
            SuiteApiResolver::<MarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                209,
            ),
            SuiteApiResolver::<MarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                209,
            ),
            unique_ptr_9096::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkerTest_NestedObjectsOnStackAreMarked_Test>>(
                    TestFactoryImpl::<MarkerTest_NestedObjectsOnStackAreMarked_Test>::internal_new_72a28(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTest_NestedObjectsOnStackAreMarked_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkerTest::dtor(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithCallback {
    pub gced_: BasicMember_GCed_ddf7,
}

impl GCedWithCallback {
    #[inline]
    pub unsafe fn local_ctor_Lambda_Lambda_224_67830(
        this: *mut Self,
        callback: MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test_TestBody_Lambda,
    ) {
        (*this).gced_ = BasicMember_GCed_ddf7::internal_new_0c6a5();
        MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test_TestBody_Lambda::call(
            &raw const callback,
            this,
        );
    }

    #[inline]
    pub unsafe fn local_ctor_Lambda_Lambda_224_4889b(
        this: *mut Self,
        callback: MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test_TestBody_Lambda,
    ) {
        (*this).gced_ = BasicMember_GCed_ddf7::internal_new_0c6a5();
        MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test_TestBody_Lambda::call(
            &raw const callback,
            this,
        );
    }

    #[inline]
    pub unsafe fn local_ctor_Lambda_Lambda_224_7c43f(
        this: *mut Self,
        callback: IncrementalMarkingTest_IncrementalStepDuringAllocation_Test_TestBody_Lambda,
    ) {
        (*this).gced_ = BasicMember_GCed_ddf7::internal_new_0c6a5();
        IncrementalMarkingTest_IncrementalStepDuringAllocation_Test_TestBody_Lambda::call(&raw const callback, this);
    }

    #[inline]
    pub unsafe fn ctor_Lambda_GCed_ptr(
        this: *mut Self,
        callback: RegisterInConstructionObject_Lambda,
        gced: *mut GCed,
    ) {
        BasicMember_GCed_ddf7::internal_ctor_T_5f805(&raw mut (*this).gced_, gced);
        RegisterInConstructionObject_Lambda::call(&raw const callback, this);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_GCed_BasicMember_GCed_ddf7_ref(visitor, &raw const (*this).gced_);
    }

    #[inline]
    pub unsafe fn gced(this: *const Self) -> *mut GCed { BasicMember_GCed_ddf7::to_GCed_ptr(&raw const (*this).gced_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test {
    pub base: MarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test_vtable {
    pub destroy: unsafe fn(*mut MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test),
    pub delete: unsafe fn(*mut MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test),
    pub SetUp: unsafe fn(*mut MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test),
    pub TearDown: unsafe fn(*mut MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test),
    pub TestBody: unsafe fn(*mut MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test),
    pub Setup: unsafe fn(
        *mut MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test_VTABLE: rt::Const<(
    rt::VTable<MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test_vtable {
        destroy: MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test::dtor,
        delete: |p0| unsafe {
            MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkerTest::ctor(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MarkerTest::InitializeMarker(
            this as *mut MarkerTest,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test_TestBody_config,
        );
        let object = cppgc_MakeGarbageCollected_GCedWithCallback_Lambda_AllocationHandle_ref_Lambda_ref_336_db24f(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &mut MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test_TestBody_Lambda {
                marker: MarkerTest::marker(this as *const MarkerTest),
            },
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object as *mut rt::c_void),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        252,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(object).IsMarked()".as_ptr(),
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
        MarkerBase::FinishMarking(
            MarkerTest::marker(this as *const MarkerTest) as *mut MarkerBase,
            embedder_stack_state::kMayContainHeapPointers,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object as *mut rt::c_void),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        254,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(object).IsMarked()".as_ptr(),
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

pub static MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test_test_info_() {
    *MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7aa0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InConstructionObjectIsEventuallyMarkedEmptyStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    243,
                );
                t_2.live()
            },
            GetTypeId_MarkerTest(),
            SuiteApiResolver::<MarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<MarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                243,
            ),
            unique_ptr_7aa0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test>,
                >(TestFactoryImpl::<
                    MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test,
                >::internal_new_258da());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkerTest::dtor(this as *mut MarkerTest); }
}

pub const MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test_TestBody_config: MarkingConfig =
    MarkingConfig {
        collection_type: collection_type::kMajor,
        stack_state: embedder_stack_state::kMayContainHeapPointers,
        marking_type: heap_marking_type::kIncremental,
        is_forced_gc: marking_config_is_forced_gc::kNotForced,
    };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test_TestBody_Lambda {
    pub marker: *mut Marker,
}

impl MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithCallback) {
        rt::local!(member, BasicMember_GCedWithCallback_146f);
        BasicMember_GCedWithCallback_146f::internal_ctor_T_5f805(member, obj);
        Visitor::Trace_GCedWithCallback(MarkerBase::Visitor((*this).marker as *mut MarkerBase), member);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test {
    pub base: MarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test_vtable {
    pub destroy: unsafe fn(*mut MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test),
    pub delete: unsafe fn(*mut MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test),
    pub SetUp: unsafe fn(*mut MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test),
    pub TearDown: unsafe fn(*mut MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test),
    pub TestBody: unsafe fn(*mut MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test),
    pub Setup: unsafe fn(
        *mut MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test_VTABLE: rt::Const<(
    rt::VTable<MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test_vtable {
        destroy: MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test::dtor,
        delete: |p0| unsafe {
            MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkerTest::ctor(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MarkerTest::InitializeMarker(
            this as *mut MarkerTest,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test_TestBody_config,
        );
        cppgc_MakeGarbageCollected_GCedWithCallback_Lambda_AllocationHandle_ref_Lambda_ref_336_cc86e(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &mut MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test_TestBody_Lambda {
                marker: MarkerTest::marker(this as *const MarkerTest),
            },
        );
    }
}

pub static MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test_test_info_() {
    *MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8f6e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InConstructionObjectIsEventuallyMarkedNonEmptyStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    257,
                );
                t_2.live()
            },
            GetTypeId_MarkerTest(),
            SuiteApiResolver::<MarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                257,
            ),
            SuiteApiResolver::<MarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                257,
            ),
            unique_ptr_8f6e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test>,
                >(TestFactoryImpl::<
                    MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test,
                >::internal_new_2ed9e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkerTest::dtor(this as *mut MarkerTest); }
}

pub const MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test_TestBody_config: MarkingConfig =
    MarkingConfig {
        collection_type: collection_type::kMajor,
        stack_state: embedder_stack_state::kMayContainHeapPointers,
        marking_type: heap_marking_type::kIncremental,
        is_forced_gc: marking_config_is_forced_gc::kNotForced,
    };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test_TestBody_Lambda {
    pub marker: *mut Marker,
}

impl MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithCallback) {
        rt::local!(member, BasicMember_GCedWithCallback_146f);
        BasicMember_GCedWithCallback_146f::internal_ctor_T_5f805(member, obj);
        Visitor::Trace_GCedWithCallback(MarkerBase::Visitor((*this).marker as *mut MarkerBase), member);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        265,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(obj).IsMarked()".as_ptr(),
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
        MarkerBase::FinishMarking((*this).marker as *mut MarkerBase, embedder_stack_state::kMayContainHeapPointers);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(obj as *mut rt::c_void),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        267,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(obj).IsMarked()".as_ptr(),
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

/// Storage that can be used to hide a pointer from the GC. Only useful when
/// dealing with the stack separately.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCObliviousObjectStorage {
    pub storage_: unique_ptr_const_void_ptr,
}

impl rt::Destroy for GCObliviousObjectStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut GCObliviousObjectStorage) { GCObliviousObjectStorage::dtor(this) }
}

impl GCObliviousObjectStorage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_const_void_ptr::__Cr_dtor_e449d(&raw mut (*this).storage_); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { storage_: make_unique_T_712::<*const rt::c_void>(std::ptr::null::<rt::c_void>()) }
    }

    #[inline]
    pub unsafe fn set_object_GCed(this: *mut Self, t: *mut GCed) {
        *(*this).storage_.get() =
            TraceTraitBase::<GCed>::internal_GetTraceDescriptor_void_ptr_c3254(t as *const rt::c_void)
                .base_object_payload;
    }

    #[inline]
    pub unsafe fn object(self) -> *const rt::c_void { *self.storage_.op_deref() }
}

#[inline(never)]
pub unsafe fn RegisterInConstructionObject(
    allocation_handle: *mut AllocationHandle,
    v: *mut Visitor,
    storage: *mut GCObliviousObjectStorage,
) {
    // Create deeper stack to avoid finding any temporary reference in the caller.
    rt::local!(space, [i8; 500]);
    // Initializing store does not trigger a write barrier.
    MakeGarbageCollected_GCedWithCallback_Lambda_GCed_ptr(
        allocation_handle,
        &mut RegisterInConstructionObject_Lambda { visitor: v, storage },
        &mut cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(allocation_handle),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterInConstructionObject_Lambda {
    pub visitor: *mut Visitor,
    pub storage: *mut GCObliviousObjectStorage,
}

impl RegisterInConstructionObject_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithCallback) {
        rt::local!(member, BasicMember_GCedWithCallback_146f);
        BasicMember_GCedWithCallback_146f::internal_ctor_T_5f805(member, obj);
        // Adds GCedWithCallback to in-construction objects.
        Visitor::Trace_GCedWithCallback((*this).visitor, member);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        303,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(obj).IsMarked()".as_ptr(),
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
        // The inner object GCed is only found if GCedWithCallback is processed.
        GCObliviousObjectStorage::set_object_GCed((*this).storage, GCedWithCallback::gced(obj));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test {
    pub base: MarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test_vtable {
    pub destroy: unsafe fn(*mut MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test),
    pub delete: unsafe fn(*mut MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test),
    pub SetUp: unsafe fn(*mut MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test),
    pub TearDown: unsafe fn(*mut MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test),
    pub TestBody: unsafe fn(*mut MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test),
    pub Setup: unsafe fn(
        *mut MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test_VTABLE: rt::Const<(
    rt::VTable<MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test_vtable {
        destroy: MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test::dtor,
        delete: |p0| unsafe {
            MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkerTest::ctor(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MarkerTest::InitializeMarker(
            this as *mut MarkerTest,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test_TestBody_config,
        );
        let mut storage = GCObliviousObjectStorage::new();
        let _storage = rt::guard(&raw mut storage);
        RegisterInConstructionObject(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            MarkerBase::Visitor(MarkerTest::marker(this as *const MarkerTest) as *mut MarkerBase),
            &raw mut storage,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_b0838(storage.object()),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        322,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(storage.object()).IsMarked()".as_ptr(),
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
        MarkerBase::FinishMarking(
            MarkerTest::marker(this as *const MarkerTest) as *mut MarkerBase,
            embedder_stack_state::kMayContainHeapPointers,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_b0838(storage.object()),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        324,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(storage.object()).IsMarked()".as_ptr(),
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

pub static MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test_test_info_() {
    *MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3040_c3040);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    314,
                );
                t_2.live()
            },
            GetTypeId_MarkerTest(),
            SuiteApiResolver::<MarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                314,
            ),
            SuiteApiResolver::<MarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                314,
            ),
            __Cr_unique_ptr_3040_c3040::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test>,
                >(TestFactoryImpl::<
                    MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test,
                >::internal_new_d2c2c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkerTest::dtor(this as *mut MarkerTest); }
}

pub const MarkerTest_InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack_Test_TestBody_config: MarkingConfig =
    MarkingConfig {
        collection_type: collection_type::kMajor,
        stack_state: embedder_stack_state::kMayContainHeapPointers,
        marking_type: heap_marking_type::kIncremental,
        is_forced_gc: marking_config_is_forced_gc::kNotForced,
    };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test {
    pub base: MarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test_vtable {
    pub destroy: unsafe fn(*mut MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test),
    pub delete: unsafe fn(*mut MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test),
    pub SetUp: unsafe fn(*mut MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test),
    pub TearDown: unsafe fn(*mut MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test),
    pub TestBody: unsafe fn(*mut MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test),
    pub Setup: unsafe fn(
        *mut MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test_VTABLE: rt::Const<(
    rt::VTable<MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test_vtable {
        destroy: MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test::dtor,
        delete: |p0| unsafe {
            MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkerTest::ctor(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(root, BasicPersistent<GCed, StrongPersistentPolicy>);
        BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_225d6(
            root,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6bacc.p() }),
        );
        let _root = rt::guard(root);
        let tmp = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        GCed::SetWeakChild(BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(root), tmp);
        MarkerTest::InitializeMarker(
            this as *mut MarkerTest,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test_TestBody_config,
        );
        while !MarkerBase::IncrementalMarkingStepForTesting(
            MarkerTest::marker(this as *const MarkerTest) as *mut MarkerBase,
            embedder_stack_state::kNoHeapPointers,
        ) {}
        // {root} object must be marked at this point because we do not allow
        // encountering kSentinelPointer in WeakMember on regular Trace() calls.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                        BasicPersistent::<GCed, StrongPersistentPolicy>::internal_Get_const_4bcfd(root)
                            as *mut rt::c_void,
                    ),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        340,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(root.Get()).IsMarked()".as_ptr(),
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
        GCed::SetWeakChild(
            BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(root),
            kSentinelPointer.internal_to_GCed_ptr_const_25_c5b67::<GCed>(),
        );
        MarkerBase::FinishMarking(
            MarkerTest::marker(this as *const MarkerTest) as *mut MarkerBase,
            embedder_stack_state::kNoHeapPointers,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_SentinelPointer_ref_GCed_ptr_ref_::<GCed>(
                &raw mut gtest_ar,
                c"kSentinelPointer".as_ptr(),
                c"root->weak_child()".as_ptr(),
                kSentinelPointer_.p(),
                &GCed::weak_child(BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(root)),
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
                        c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                        343,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test_test_info_() {
    *MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0d61);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SentinelNotClearedOnWeakPersistentHandling".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    327,
                );
                t_2.live()
            },
            GetTypeId_MarkerTest(),
            SuiteApiResolver::<MarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                327,
            ),
            SuiteApiResolver::<MarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                327,
            ),
            unique_ptr_0d61::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test>,
                >(TestFactoryImpl::<
                    MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test,
                >::internal_new_b5e92());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkerTest::dtor(this as *mut MarkerTest); }
}

pub const MarkerTest_SentinelNotClearedOnWeakPersistentHandling_Test_TestBody_config: MarkingConfig = MarkingConfig {
    collection_type: collection_type::kMajor,
    stack_state: embedder_stack_state::kNoHeapPointers,
    marking_type: heap_marking_type::kIncremental,
    is_forced_gc: marking_config_is_forced_gc::kNotForced,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectWithEphemeronPair {
    pub ephemeron_pair_: EphemeronPair<SimpleObject, SimpleObject>,
}

impl ObjectWithEphemeronPair {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, handle: *mut AllocationHandle) {
        EphemeronPair::<SimpleObject, SimpleObject>::ctor(
            &raw mut (*this).ephemeron_pair_,
            MakeGarbageCollected_SimpleObject(handle),
            MakeGarbageCollected_SimpleObject(handle),
        );
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        // First trace the ephemeron pair. The key is not yet marked as live, so the
        // pair should be recorded for later processing. Then strongly mark the key.
        // Marking the key will not trigger another worklist processing iteration,
        // as it merely continues the same loop for regular objects and will leave
        // the main marking worklist empty. If recording the ephemeron pair doesn't
        // as well, we will get a crash when destroying the marker.
        Visitor::Trace_SimpleObject_SimpleObject(visitor, &raw const (*this).ephemeron_pair_);
        Visitor::TraceStrongly_SimpleObject(visitor, &raw const (*this).ephemeron_pair_.key);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_MarkerProcessesAllEphemeronPairs_Test {
    pub base: MarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest_MarkerProcessesAllEphemeronPairs_Test_vtable {
    pub destroy: unsafe fn(*mut MarkerTest_MarkerProcessesAllEphemeronPairs_Test),
    pub delete: unsafe fn(*mut MarkerTest_MarkerProcessesAllEphemeronPairs_Test),
    pub SetUp: unsafe fn(*mut MarkerTest_MarkerProcessesAllEphemeronPairs_Test),
    pub TearDown: unsafe fn(*mut MarkerTest_MarkerProcessesAllEphemeronPairs_Test),
    pub TestBody: unsafe fn(*mut MarkerTest_MarkerProcessesAllEphemeronPairs_Test),
    pub Setup:
        unsafe fn(*mut MarkerTest_MarkerProcessesAllEphemeronPairs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkerTest_MarkerProcessesAllEphemeronPairs_Test_VTABLE: rt::Const<(
    rt::VTable<MarkerTest_MarkerProcessesAllEphemeronPairs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTest_MarkerProcessesAllEphemeronPairs_Test_vtable {
        destroy: MarkerTest_MarkerProcessesAllEphemeronPairs_Test::dtor,
        delete: |p0| unsafe {
            MarkerTest_MarkerProcessesAllEphemeronPairs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkerTest_MarkerProcessesAllEphemeronPairs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkerTest_MarkerProcessesAllEphemeronPairs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkerTest::ctor(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkerTest_MarkerProcessesAllEphemeronPairs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(obj, BasicPersistent<ObjectWithEphemeronPair, StrongPersistentPolicy>);
        BasicPersistent::<ObjectWithEphemeronPair, StrongPersistentPolicy>::ctor_ObjectWithEphemeronPair_ptr(
            obj,
            MakeGarbageCollected_d757(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_da6d5.p() }),
        );
        let _obj = rt::guard(obj);
        MarkerTest::InitializeMarker(
            this as *mut MarkerTest,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            MarkerTest_MarkerProcessesAllEphemeronPairs_Test_TestBody_config,
        );
        MarkerBase::FinishMarking(
            MarkerTest::marker(this as *const MarkerTest) as *mut MarkerBase,
            embedder_stack_state::kNoHeapPointers,
        );
        MarkerTest::ResetMarker(this as *mut MarkerTest);
    }
}

pub static MarkerTest_MarkerProcessesAllEphemeronPairs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkerTest_MarkerProcessesAllEphemeronPairs_Test_test_info_() {
    *MarkerTest_MarkerProcessesAllEphemeronPairs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3ac8_13ac8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MarkerProcessesAllEphemeronPairs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    377,
                );
                t_2.live()
            },
            GetTypeId_MarkerTest(),
            SuiteApiResolver::<MarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                377,
            ),
            SuiteApiResolver::<MarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                377,
            ),
            __Cr_unique_ptr_3ac8_13ac8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkerTest_MarkerProcessesAllEphemeronPairs_Test>>(
                    TestFactoryImpl::<MarkerTest_MarkerProcessesAllEphemeronPairs_Test>::internal_new_1c8e5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTest_MarkerProcessesAllEphemeronPairs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkerTest::dtor(this as *mut MarkerTest); }
}

pub const MarkerTest_MarkerProcessesAllEphemeronPairs_Test_TestBody_config: MarkingConfig = MarkingConfig {
    collection_type: collection_type::kMajor,
    stack_state: embedder_stack_state::kNoHeapPointers,
    marking_type: heap_marking_type::kAtomic,
    is_forced_gc: marking_config_is_forced_gc::kNotForced,
};

// Incremental Marking

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTest_vtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingTest),
    pub delete: unsafe fn(*mut IncrementalMarkingTest),
    pub SetUp: unsafe fn(*mut IncrementalMarkingTest),
    pub TearDown: unsafe fn(*mut IncrementalMarkingTest),
    pub TestBody: unsafe fn(*mut IncrementalMarkingTest),
    pub Setup: unsafe fn(*mut IncrementalMarkingTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IncrementalMarkingTest_VTABLE: rt::Const<(rt::VTable<IncrementalMarkingTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IncrementalMarkingTest_vtable {
            destroy: IncrementalMarkingTest::dtor,
            delete: |p0| unsafe {
                IncrementalMarkingTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl IncrementalMarkingTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const IncrementalMarkingTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }

    pub const IncrementalPreciseMarkingConfig: MarkingConfig = MarkingConfig {
        collection_type: collection_type::kMajor,
        stack_state: embedder_stack_state::kNoHeapPointers,
        marking_type: heap_marking_type::kIncremental,
        is_forced_gc: marking_config_is_forced_gc::kNotForced,
    };

    #[inline]
    pub unsafe fn FinishSteps(this: *mut Self, stack_state: EmbedderStackState) {
        while !Self::SingleStep(this, stack_state) {}
    }

    #[inline]
    pub unsafe fn FinishMarking(this: *mut Self) {
        MarkerBase::FinishMarking(
            (*TestWithHeap::GetMarkerRef(this as *mut TestWithHeap)).op_arrow(),
            embedder_stack_state::kMayContainHeapPointers,
        );
        // Pretend do finish sweeping as StatsCollector verifies that Notify*
        // methods are called in the right order.
        unique_ptr_MarkerBase::reset_MarkerBase_ptr(
            TestWithHeap::GetMarkerRef(this as *mut TestWithHeap),
            std::ptr::null_mut::<MarkerBase>(),
        );
        StatsCollector::NotifySweepingCompleted(
            HeapBase::stats_collector(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                this as *const TestWithHeap,
            )) as *mut HeapBase),
            heap_sweeping_type::kIncremental,
        );
    }

    #[inline]
    pub unsafe fn InitializeMarker(
        this: *mut Self,
        heap: *mut HeapBase,
        platform: *mut Platform,
        config: MarkingConfig,
    ) {
        {
            rt::temp!(t_2, unique_ptr_Marker);
            *t_2.p() = make_unique_Marker_0(heap, platform, config);
            let a_1 = t_2.live();
            unique_ptr_MarkerBase::__Cr_op_assign_T_213_8bd7d::<Marker>(
                TestWithHeap::GetMarkerRef(this as *mut TestWithHeap),
                a_1,
            );
        }
        MarkerBase::StartMarking((*TestWithHeap::GetMarkerRef(this as *mut TestWithHeap)).op_arrow());
    }

    #[inline]
    pub unsafe fn SingleStep(this: *mut Self, stack_state: EmbedderStackState) -> bool {
        MarkerBase::IncrementalMarkingStepForTesting(
            (*TestWithHeap::GetMarkerRef(this as *mut TestWithHeap)).op_arrow(),
            stack_state,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test {
    pub base: IncrementalMarkingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test_vtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test),
    pub delete: unsafe fn(*mut IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test),
    pub SetUp: unsafe fn(*mut IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test),
    pub TearDown: unsafe fn(*mut IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test),
    pub TestBody: unsafe fn(*mut IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test),
    pub Setup: unsafe fn(
        *mut IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test_vtable {
        destroy: IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test::dtor,
        delete: |p0| unsafe {
            IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IncrementalMarkingTest::ctor(this as *mut IncrementalMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(root, BasicPersistent<GCed, StrongPersistentPolicy>);
        BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_225d6(
            root,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_35ba3.p() }),
        );
        let _root = rt::guard(root);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                        BasicPersistent::<GCed, StrongPersistentPolicy>::to_GCed_ptr(root) as *mut rt::c_void,
                    ),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        429,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(root).IsMarked()".as_ptr(),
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
        IncrementalMarkingTest::InitializeMarker(
            this as *mut IncrementalMarkingTest,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            IncrementalMarkingTest::IncrementalPreciseMarkingConfig,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                        BasicPersistent::<GCed, StrongPersistentPolicy>::to_GCed_ptr(root) as *mut rt::c_void,
                    ),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        432,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(root).IsMarked()".as_ptr(),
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
        IncrementalMarkingTest::FinishMarking(this as *mut IncrementalMarkingTest);
    }
}

pub static IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test_test_info_() {
    *IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c203);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IncrementalMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RootIsMarkedAfterMarkingStarted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    427,
                );
                t_2.live()
            },
            GetTypeId_IncrementalMarkingTest(),
            SuiteApiResolver::<IncrementalMarkingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                427,
            ),
            SuiteApiResolver::<IncrementalMarkingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                427,
            ),
            unique_ptr_c203::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test>,
                >(TestFactoryImpl::<
                    IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test,
                >::internal_new_f96f3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingTest_RootIsMarkedAfterMarkingStarted_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IncrementalMarkingTest::dtor(this as *mut IncrementalMarkingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test {
    pub base: IncrementalMarkingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test_vtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test),
    pub delete: unsafe fn(*mut IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test),
    pub SetUp: unsafe fn(*mut IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test),
    pub TearDown: unsafe fn(*mut IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test),
    pub TestBody: unsafe fn(*mut IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test),
    pub Setup: unsafe fn(
        *mut IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test_vtable {
        destroy: IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test::dtor,
        delete: |p0| unsafe {
            IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IncrementalMarkingTest::ctor(this as *mut IncrementalMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(root, BasicPersistent<GCed, StrongPersistentPolicy>);
        BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_225d6(
            root,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f85e1.p() }),
        );
        let _root = rt::guard(root);
        GCed::SetChild(
            BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(root),
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
        );
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(GCed::child(BasicPersistent::<
            GCed,
            StrongPersistentPolicy,
        >::op_arrow(root))
            as *mut rt::c_void);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        440,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        IncrementalMarkingTest::InitializeMarker(
            this as *mut IncrementalMarkingTest,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            IncrementalMarkingTest::IncrementalPreciseMarkingConfig,
        );
        IncrementalMarkingTest::FinishSteps(this as *mut IncrementalMarkingTest, embedder_stack_state::kNoHeapPointers);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        444,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        IncrementalMarkingTest::FinishMarking(this as *mut IncrementalMarkingTest);
    }
}

pub static IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test_test_info_() {
    *IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e415_660dac770318e415);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IncrementalMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MemberIsMarkedAfterMarkingSteps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    436,
                );
                t_2.live()
            },
            GetTypeId_IncrementalMarkingTest(),
            SuiteApiResolver::<IncrementalMarkingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                436,
            ),
            SuiteApiResolver::<IncrementalMarkingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                436,
            ),
            __Cr_unique_ptr_e415_660dac770318e415::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test>,
                >(TestFactoryImpl::<
                    IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test,
                >::internal_new_7de83());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingTest_MemberIsMarkedAfterMarkingSteps_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IncrementalMarkingTest::dtor(this as *mut IncrementalMarkingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test {
    pub base: IncrementalMarkingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test_vtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test),
    pub delete: unsafe fn(*mut IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test),
    pub SetUp: unsafe fn(*mut IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test),
    pub TearDown: unsafe fn(*mut IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test),
    pub TestBody: unsafe fn(*mut IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test),
    pub Setup: unsafe fn(
        *mut IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test_vtable {
        destroy: IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test::dtor,
        delete: |p0| unsafe {
            IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IncrementalMarkingTest::ctor(this as *mut IncrementalMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(root, BasicPersistent<GCed, StrongPersistentPolicy>);
        BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_225d6(
            root,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bad13.p() }),
        );
        let _root = rt::guard(root);
        IncrementalMarkingTest::InitializeMarker(
            this as *mut IncrementalMarkingTest,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            IncrementalMarkingTest::IncrementalPreciseMarkingConfig,
        );
        GCed::SetChild(
            BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(root),
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
        );
        IncrementalMarkingTest::FinishSteps(this as *mut IncrementalMarkingTest, embedder_stack_state::kNoHeapPointers);
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(GCed::child(BasicPersistent::<
            GCed,
            StrongPersistentPolicy,
        >::op_arrow(root))
            as *mut rt::c_void);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        456,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        IncrementalMarkingTest::FinishMarking(this as *mut IncrementalMarkingTest);
    }
}

pub static IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test_test_info_() {
    *IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_864c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IncrementalMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MemberWithWriteBarrierIsMarkedAfterMarkingSteps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    449,
                );
                t_2.live()
            },
            GetTypeId_IncrementalMarkingTest(),
            SuiteApiResolver::<IncrementalMarkingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                449,
            ),
            SuiteApiResolver::<IncrementalMarkingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                449,
            ),
            unique_ptr_864c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test>,
                >(TestFactoryImpl::<
                    IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test,
                >::internal_new_51fcc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingTest_MemberWithWriteBarrierIsMarkedAfterMarkingSteps_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IncrementalMarkingTest::dtor(this as *mut IncrementalMarkingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Holder {
    pub member_: BasicMember_GCedWithCallback_146f,
}

impl Holder {
    #[inline]
    pub unsafe fn new() -> Self { Self { member_: BasicMember_GCedWithCallback_146f::internal_new_0c6a5() } }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_GCedWithCallback(visitor, &raw const (*this).member_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTest_IncrementalStepDuringAllocation_Test {
    pub base: IncrementalMarkingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTest_IncrementalStepDuringAllocation_Test_vtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingTest_IncrementalStepDuringAllocation_Test),
    pub delete: unsafe fn(*mut IncrementalMarkingTest_IncrementalStepDuringAllocation_Test),
    pub SetUp: unsafe fn(*mut IncrementalMarkingTest_IncrementalStepDuringAllocation_Test),
    pub TearDown: unsafe fn(*mut IncrementalMarkingTest_IncrementalStepDuringAllocation_Test),
    pub TestBody: unsafe fn(*mut IncrementalMarkingTest_IncrementalStepDuringAllocation_Test),
    pub Setup: unsafe fn(
        *mut IncrementalMarkingTest_IncrementalStepDuringAllocation_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IncrementalMarkingTest_IncrementalStepDuringAllocation_Test_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingTest_IncrementalStepDuringAllocation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingTest_IncrementalStepDuringAllocation_Test_vtable {
        destroy: IncrementalMarkingTest_IncrementalStepDuringAllocation_Test::dtor,
        delete: |p0| unsafe {
            IncrementalMarkingTest_IncrementalStepDuringAllocation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IncrementalMarkingTest_IncrementalStepDuringAllocation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IncrementalMarkingTest_IncrementalStepDuringAllocation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IncrementalMarkingTest::ctor(this as *mut IncrementalMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const IncrementalMarkingTest_IncrementalStepDuringAllocation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(holder, BasicPersistent<Holder, StrongPersistentPolicy>);
        BasicPersistent::<Holder, StrongPersistentPolicy>::internal_ctor_Holder_ptr_SourceLocation_012ac(
            holder,
            cppgc_MakeGarbageCollected_Holder_AllocationHandle_ref_336_cb21a(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3c785.p() }),
        );
        let _holder = rt::guard(holder);
        IncrementalMarkingTest::InitializeMarker(
            this as *mut IncrementalMarkingTest,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            IncrementalMarkingTest::IncrementalPreciseMarkingConfig,
        );
        let mut header = std::ptr::null::<HeapObjectHeader>();
        cppgc_MakeGarbageCollected_GCedWithCallback_Lambda_AllocationHandle_ref_Lambda_ref_336_f8b9d(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &mut IncrementalMarkingTest_IncrementalStepDuringAllocation_Test_TestBody_Lambda {
                this_: this,
                holder,
                header: &raw mut header,
            },
        );
        IncrementalMarkingTest::FinishSteps(this as *mut IncrementalMarkingTest, embedder_stack_state::kNoHeapPointers);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        484,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header->IsMarked()".as_ptr(),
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
        IncrementalMarkingTest::FinishMarking(this as *mut IncrementalMarkingTest);
    }
}

pub static IncrementalMarkingTest_IncrementalStepDuringAllocation_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_IncrementalMarkingTest_IncrementalStepDuringAllocation_Test_test_info_() {
    *IncrementalMarkingTest_IncrementalStepDuringAllocation_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_04e1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IncrementalMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IncrementalStepDuringAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    469,
                );
                t_2.live()
            },
            GetTypeId_IncrementalMarkingTest(),
            SuiteApiResolver::<IncrementalMarkingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                469,
            ),
            SuiteApiResolver::<IncrementalMarkingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                469,
            ),
            unique_ptr_04e1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<IncrementalMarkingTest_IncrementalStepDuringAllocation_Test>,
                >(TestFactoryImpl::<
                    IncrementalMarkingTest_IncrementalStepDuringAllocation_Test,
                >::internal_new_47e5e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingTest_IncrementalStepDuringAllocation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IncrementalMarkingTest::dtor(this as *mut IncrementalMarkingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTest_IncrementalStepDuringAllocation_Test_TestBody_Lambda {
    pub this_: *mut IncrementalMarkingTest_IncrementalStepDuringAllocation_Test,
    pub holder: *mut BasicPersistent<Holder, StrongPersistentPolicy>,
    pub header: *mut *const HeapObjectHeader,
}

impl IncrementalMarkingTest_IncrementalStepDuringAllocation_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithCallback) {
        *(*this).header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(obj as *mut rt::c_void);
        BasicMember_GCedWithCallback_146f::internal_op_assign_T_b2b1d(
            &raw mut (*BasicPersistent::<Holder, StrongPersistentPolicy>::op_arrow((*this).holder)).member_,
            obj,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(*(*this).header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        479,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header->IsMarked()".as_ptr(),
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
        IncrementalMarkingTest::FinishSteps(
            (*this).this_ as *mut IncrementalMarkingTest,
            embedder_stack_state::kMayContainHeapPointers,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(*(*this).header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        481,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header->IsMarked()".as_ptr(),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test {
    pub base: IncrementalMarkingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test_vtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test),
    pub delete: unsafe fn(*mut IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test),
    pub SetUp: unsafe fn(*mut IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test),
    pub TearDown: unsafe fn(*mut IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test),
    pub TestBody: unsafe fn(*mut IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test),
    pub Setup: unsafe fn(
        *mut IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test_vtable {
        destroy: IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test::dtor,
        delete: |p0| unsafe {
            IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IncrementalMarkingTest::ctor(this as *mut IncrementalMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        IncrementalMarkingTest::InitializeMarker(
            this as *mut IncrementalMarkingTest,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            IncrementalMarkingTest::IncrementalPreciseMarkingConfig,
        );
        IncrementalMarkingTest::FinishSteps(this as *mut IncrementalMarkingTest, embedder_stack_state::kNoHeapPointers);
        IncrementalMarkingTest::FinishMarking(this as *mut IncrementalMarkingTest);
    }
}

pub static IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test_test_info_() {
    *IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9c24);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IncrementalMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MarkingRunsOutOfWorkEventually".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    488,
                );
                t_2.live()
            },
            GetTypeId_IncrementalMarkingTest(),
            SuiteApiResolver::<IncrementalMarkingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                488,
            ),
            SuiteApiResolver::<IncrementalMarkingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                488,
            ),
            unique_ptr_9c24::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test>,
                >(TestFactoryImpl::<
                    IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test,
                >::internal_new_3305a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingTest_MarkingRunsOutOfWorkEventually_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IncrementalMarkingTest::dtor(this as *mut IncrementalMarkingTest); }
}
