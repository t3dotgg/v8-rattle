// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/workloads-unittest.cc

use crate::include::cppgc::allocation::AdditionalBytes;
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::member::{BasicMember_PointsBack_77e0, BasicMember_SubData_7dce, BasicMember_SuperClass_223c};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_ae2a, unique_ptr_b6a5};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::heap::cppgc_internal::globals::{kAllocationGranularity, kPageSize};
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::object_view::ObjectView;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_DynamicallySizedObject, MakeGarbageCollected_PointsBack, MakeGarbageCollected_SubClass_7990,
    MakeGarbageCollected_SubData, MakeGarbageCollected_SuperClass_50b5,
};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_31a40, __Cr_source_location___impl_value_6a80a,
    __Cr_source_location___impl_value_72d35, __Cr_source_location___impl_value_c5ae5,
    __Cr_source_location___impl_value_c95f4, __Cr_source_location___impl_value_dfa8c,
};
use crate::test_::unittests::copies::src::base::logging::CmpGTImpl_u32_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WorkloadsTest;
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
pub struct WorkloadsTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkloadsTest_vtable {
    pub destroy: unsafe fn(*mut WorkloadsTest),
    pub delete: unsafe fn(*mut WorkloadsTest),
    pub SetUp: unsafe fn(*mut WorkloadsTest),
    pub TearDown: unsafe fn(*mut WorkloadsTest),
    pub TestBody: unsafe fn(*mut WorkloadsTest),
    pub Setup: unsafe fn(*mut WorkloadsTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkloadsTest_VTABLE: rt::Const<(rt::VTable<WorkloadsTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkloadsTest_vtable {
        destroy: WorkloadsTest::dtor,
        delete: |p0| unsafe {
            WorkloadsTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WorkloadsTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const WorkloadsTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }

    #[inline]
    pub unsafe fn ConservativeGC(this: *mut Self) {
        Heap::CollectGarbage(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap)),
            GCConfig::ConservativeAtomicConfig(),
        );
    }

    #[inline]
    pub unsafe fn PreciseGC(this: *mut Self) {
        Heap::CollectGarbage(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap)),
            GCConfig::PreciseAtomicConfig(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointsBack {
    pub back_pointer_: BasicMember_SuperClass_223c,
}

impl PointsBack {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { back_pointer_: BasicMember_SuperClass_223c::internal_new_0c6a5() };
        *PointsBack_alive_count_.p() = (*PointsBack_alive_count_.p()).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *PointsBack_alive_count_.p() = (*PointsBack_alive_count_.p()).wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn SetBackPointer(this: *mut Self, back_pointer: *mut SuperClass) {
        BasicMember_SuperClass_223c::internal_op_assign_T_b2b1d(&raw mut (*this).back_pointer_, back_pointer);
    }

    #[inline]
    pub unsafe fn BackPointer(this: *const Self) -> *mut SuperClass {
        BasicMember_SuperClass_223c::to_SuperClass_ptr(&raw const (*this).back_pointer_)
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_SuperClass(visitor, &raw const (*this).back_pointer_);
    }
}

pub static PointsBack_alive_count_: rt::Global<i32> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuperClass_vtable {
    pub destroy: unsafe fn(*mut SuperClass),
    pub delete: unsafe fn(*mut SuperClass),
    pub Trace: unsafe fn(*const SuperClass, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuperClass {
    pub vptr: *const rt::Table,
    pub points_back_: BasicMember_PointsBack_77e0,
}

pub static SuperClass_VTABLE: rt::Const<(rt::VTable<SuperClass_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SuperClass_vtable {
        destroy: SuperClass::dtor,
        delete: |p0| unsafe {
            SuperClass::dtor(p0);
            GarbageCollected::<SuperClass>::op_delete(p0 as *mut rt::c_void);
        },
        Trace: SuperClass::Trace,
    },
},));

impl SuperClass {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, points_back: *mut PointsBack) {
        (*this).vptr = &raw const SuperClass_VTABLE.0.0.slots as *const rt::Table;
        BasicMember_PointsBack_77e0::internal_ctor_T_5f805(&raw mut (*this).points_back_, points_back);
        PointsBack::SetBackPointer(
            BasicMember_PointsBack_77e0::internal_op_arrow_const_48e79(&raw const (*this).points_back_),
            this,
        );
        *SuperClass_alive_count_.p() = (*SuperClass_alive_count_.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const SuperClass_VTABLE.0.0.slots as *const rt::Table;
        *SuperClass_alive_count_.p() = (*SuperClass_alive_count_.p()).wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn InvokeConservativeGCAndExpect(
        this: *mut Self,
        test: *mut WorkloadsTest,
        target: *mut Self,
        points_back: *mut PointsBack,
        super_class_count: i32,
    ) {
        WorkloadsTest::ConservativeGC(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<PointsBack>(
                &raw mut gtest_ar,
                c"points_back".as_ptr(),
                c"target->GetPointsBack()".as_ptr(),
                &raw const points_back,
                &Self::GetPointsBack(target),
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"super_class_count".as_ptr(),
                c"SuperClass::alive_count_".as_ptr(),
                &raw const super_class_count,
                SuperClass_alive_count_.p(),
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_PointsBack(visitor, &raw const (*this).points_back_);
    }

    #[inline]
    pub unsafe fn GetPointsBack(this: *const Self) -> *mut PointsBack {
        BasicMember_PointsBack_77e0::internal_Get_const_8bca7(&raw const (*this).points_back_)
    }
}

pub static SuperClass_alive_count_: rt::Global<i32> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubData {
    pub _empty: u8,
}

impl SubData {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { _empty: 0 };
        *SubData_alive_count_.p() = (*SubData_alive_count_.p()).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *SubData_alive_count_.p() = (*SubData_alive_count_.p()).wrapping_sub(1); }
}

pub static SubData_alive_count_: rt::Global<i32> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubClass_vtable {
    pub destroy: unsafe fn(*mut SubClass),
    pub delete: unsafe fn(*mut SubClass),
    pub Trace: unsafe fn(*const SubClass, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubClass {
    pub vptr: *const rt::Table,
    pub points_back_: BasicMember_PointsBack_77e0,
    pub data_: BasicMember_SubData_7dce,
}

pub static SubClass_VTABLE: rt::Const<(rt::VTable<SubClass_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SubClass_vtable {
        destroy: SubClass::dtor,
        delete: |p0| unsafe {
            SubClass::dtor(p0);
            GarbageCollected::<SuperClass>::op_delete(p0 as *mut rt::c_void);
        },
        Trace: SubClass::Trace,
    },
},));

impl SubClass {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocation_handle: *mut AllocationHandle, points_back: *mut PointsBack) {
        SuperClass::ctor(this as *mut SuperClass, points_back);
        (*this).vptr = &raw const SubClass_VTABLE.0.0.slots as *const rt::Table;
        BasicMember_SubData_7dce::internal_ctor_T_5f805(
            &raw mut (*this).data_,
            MakeGarbageCollected_SubData(allocation_handle),
        );
        *SubClass_alive_count_.p() = (*SubClass_alive_count_.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *SubClass_alive_count_.p() = (*SubClass_alive_count_.p()).wrapping_sub(1);
        SuperClass::dtor(this as *mut SuperClass);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_SubData(visitor, &raw const (*this).data_);
        SuperClass::Trace(this as *const SuperClass, visitor);
    }
}

pub static SubClass_alive_count_: rt::Global<i32> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkloadsTest_Transition_Test {
    pub base: WorkloadsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkloadsTest_Transition_Test_vtable {
    pub destroy: unsafe fn(*mut WorkloadsTest_Transition_Test),
    pub delete: unsafe fn(*mut WorkloadsTest_Transition_Test),
    pub SetUp: unsafe fn(*mut WorkloadsTest_Transition_Test),
    pub TearDown: unsafe fn(*mut WorkloadsTest_Transition_Test),
    pub TestBody: unsafe fn(*mut WorkloadsTest_Transition_Test),
    pub Setup: unsafe fn(*mut WorkloadsTest_Transition_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkloadsTest_Transition_Test_VTABLE: rt::Const<(rt::VTable<WorkloadsTest_Transition_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkloadsTest_Transition_Test_vtable {
            destroy: WorkloadsTest_Transition_Test::dtor,
            delete: |p0| unsafe {
                WorkloadsTest_Transition_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WorkloadsTest_Transition_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WorkloadsTest_Transition_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        *PointsBack_alive_count_.p() = 0;
        *SuperClass_alive_count_.p() = 0;
        *SubClass_alive_count_.p() = 0;
        *SubData_alive_count_.p() = 0;
        rt::local!(points_back1, BasicPersistent<PointsBack, StrongPersistentPolicy>);
        BasicPersistent::<PointsBack, StrongPersistentPolicy>::ctor_PointsBack_ptr(
            points_back1,
            MakeGarbageCollected_PointsBack(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c5ae5.p() }),
        );
        let _points_back1 = rt::guard(points_back1);
        rt::local!(points_back2, BasicPersistent<PointsBack, StrongPersistentPolicy>);
        BasicPersistent::<PointsBack, StrongPersistentPolicy>::ctor_PointsBack_ptr(
            points_back2,
            MakeGarbageCollected_PointsBack(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c95f4.p() }),
        );
        let _points_back2 = rt::guard(points_back2);
        rt::local!(super_class, BasicPersistent<SuperClass, StrongPersistentPolicy>);
        BasicPersistent::<SuperClass, StrongPersistentPolicy>::ctor_SuperClass_ptr(
            super_class,
            MakeGarbageCollected_SuperClass_50b5(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                points_back1,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_72d35.p() }),
        );
        let _super_class = rt::guard(super_class);
        rt::local!(sub_class, BasicPersistent<SubClass, StrongPersistentPolicy>);
        BasicPersistent::<SubClass, StrongPersistentPolicy>::ctor_SubClass_ptr(
            sub_class,
            MakeGarbageCollected_SubClass_7990(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                points_back2,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_31a40.p() }),
        );
        let _sub_class = rt::guard(sub_class);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"PointsBack::alive_count_".as_ptr(),
                &2,
                PointsBack_alive_count_.p(),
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"SuperClass::alive_count_".as_ptr(),
                &2,
                SuperClass_alive_count_.p(),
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SubClass::alive_count_".as_ptr(),
                &1,
                SubClass_alive_count_.p(),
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SubData::alive_count_".as_ptr(),
                &1,
                SubData_alive_count_.p(),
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        WorkloadsTest::PreciseGC(this as *mut WorkloadsTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"PointsBack::alive_count_".as_ptr(),
                &2,
                PointsBack_alive_count_.p(),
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"SuperClass::alive_count_".as_ptr(),
                &2,
                SuperClass_alive_count_.p(),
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SubClass::alive_count_".as_ptr(),
                &1,
                SubClass_alive_count_.p(),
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SubData::alive_count_".as_ptr(),
                &1,
                SubData_alive_count_.p(),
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        SuperClass::InvokeConservativeGCAndExpect(
            BasicPersistent::<SuperClass, StrongPersistentPolicy>::op_arrow(super_class),
            this as *mut WorkloadsTest,
            BasicPersistent::<SuperClass, StrongPersistentPolicy>::internal_Release_c007d(super_class),
            BasicPersistent::<PointsBack, StrongPersistentPolicy>::internal_Get_const_4bcfd(points_back1),
            2,
        );
        WorkloadsTest::PreciseGC(this as *mut WorkloadsTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"PointsBack::alive_count_".as_ptr(),
                &2,
                PointsBack_alive_count_.p(),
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SuperClass::alive_count_".as_ptr(),
                &1,
                SuperClass_alive_count_.p(),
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        150,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SubClass::alive_count_".as_ptr(),
                &1,
                SubClass_alive_count_.p(),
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        151,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SubData::alive_count_".as_ptr(),
                &1,
                SubData_alive_count_.p(),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<SuperClass>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"points_back1->BackPointer()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PointsBack::BackPointer(BasicPersistent::<PointsBack, StrongPersistentPolicy>::op_arrow(points_back1)),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        153,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        BasicPersistent::<PointsBack, StrongPersistentPolicy>::internal_Release_c007d(points_back1);
        WorkloadsTest::PreciseGC(this as *mut WorkloadsTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"PointsBack::alive_count_".as_ptr(),
                &1,
                PointsBack_alive_count_.p(),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        157,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SuperClass::alive_count_".as_ptr(),
                &1,
                SuperClass_alive_count_.p(),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SubClass::alive_count_".as_ptr(),
                &1,
                SubClass_alive_count_.p(),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SubData::alive_count_".as_ptr(),
                &1,
                SubData_alive_count_.p(),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        SuperClass::InvokeConservativeGCAndExpect(
            BasicPersistent::<SubClass, StrongPersistentPolicy>::op_arrow(sub_class) as *mut SuperClass,
            this as *mut WorkloadsTest,
            BasicPersistent::<SubClass, StrongPersistentPolicy>::internal_Release_c007d(sub_class) as *mut SuperClass,
            BasicPersistent::<PointsBack, StrongPersistentPolicy>::internal_Get_const_4bcfd(points_back2),
            1,
        );
        WorkloadsTest::PreciseGC(this as *mut WorkloadsTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"PointsBack::alive_count_".as_ptr(),
                &1,
                PointsBack_alive_count_.p(),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SuperClass::alive_count_".as_ptr(),
                &0,
                SuperClass_alive_count_.p(),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SubClass::alive_count_".as_ptr(),
                &0,
                SubClass_alive_count_.p(),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SubData::alive_count_".as_ptr(),
                &0,
                SubData_alive_count_.p(),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<SuperClass>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"points_back2->BackPointer()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PointsBack::BackPointer(BasicPersistent::<PointsBack, StrongPersistentPolicy>::op_arrow(points_back2)),
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        BasicPersistent::<PointsBack, StrongPersistentPolicy>::internal_Release_c007d(points_back2);
        WorkloadsTest::PreciseGC(this as *mut WorkloadsTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"PointsBack::alive_count_".as_ptr(),
                &0,
                PointsBack_alive_count_.p(),
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_67, Message);
                    rt::temp!(t_69, AssertHelper);
                    Message::ctor(t_67.p());
                    let a_68 = t_67.live() as *const Message;
                    AssertHelper::ctor(
                        t_69.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_69.live(), a_68);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SuperClass::alive_count_".as_ptr(),
                &0,
                SuperClass_alive_count_.p(),
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_70, Message);
                    rt::temp!(t_72, AssertHelper);
                    Message::ctor(t_70.p());
                    let a_71 = t_70.live() as *const Message;
                    AssertHelper::ctor(
                        t_72.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        174,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_72.live(), a_71);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SubClass::alive_count_".as_ptr(),
                &0,
                SubClass_alive_count_.p(),
            );
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor(
                        t_75.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        175,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SubData::alive_count_".as_ptr(),
                &0,
                SubData_alive_count_.p(),
            );
            let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_76, Message);
                    rt::temp!(t_78, AssertHelper);
                    Message::ctor(t_76.p());
                    let a_77 = t_76.live() as *const Message;
                    AssertHelper::ctor(
                        t_78.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_78.live(), a_77);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_dd46(
                &raw mut gtest_ar,
                c"super_class".as_ptr(),
                c"sub_class".as_ptr(),
                super_class,
                sub_class,
            );
            let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_79, Message);
                    rt::temp!(t_81, AssertHelper);
                    Message::ctor(t_79.p());
                    let a_80 = t_79.live() as *const Message;
                    AssertHelper::ctor(
                        t_81.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_81.live(), a_80);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WorkloadsTest::ctor(this as *mut WorkloadsTest);
        *(this as *mut *const rt::Table) =
            &raw const WorkloadsTest_Transition_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkloadsTest_Transition_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkloadsTest_Transition_Test_test_info_() {
    *WorkloadsTest_Transition_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b6a5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WorkloadsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Transition".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    121,
                );
                t_2.live()
            },
            GetTypeId_WorkloadsTest(),
            SuiteApiResolver::<WorkloadsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<WorkloadsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                121,
            ),
            unique_ptr_b6a5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WorkloadsTest_Transition_Test>>(TestFactoryImpl::<
                    WorkloadsTest_Transition_Test,
                >::internal_new_d13af(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkloadsTest_Transition_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WorkloadsTest::dtor(this as *mut WorkloadsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DynamicallySizedObject {
    pub _empty: u8,
}

impl DynamicallySizedObject {
    #[inline]
    pub unsafe fn Create(allocation_handle: *mut AllocationHandle, size: u32) -> *mut Self {
        let _cmp = CmpGTImpl_u32_usize(size, size_of::<Self>());
        rt::check!(_cmp, V8_Fatal, c"size > sizeof(DynamicallySizedObject)");
        MakeGarbageCollected_DynamicallySizedObject(
            allocation_handle,
            AdditionalBytes::new(size.wrapping_sub(size_of::<Self>() as u32)),
        )
    }

    #[inline]
    pub unsafe fn Get(this: *mut Self, i: i32) -> u8 { *(this as *mut u8).offset(i as isize) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeCounter {
    pub accumulated_size_: usize,
}

impl ObjectSizeCounter {
    #[inline]
    pub unsafe fn new() -> Self { Self { accumulated_size_: 0 } }

    #[inline]
    pub unsafe fn GetSize(this: *mut Self, heap: *mut RawHeap) -> usize {
        HeapVisitor::<Self>::internal_Traverse_RawHeap_ref_6df13(this as *mut HeapVisitor<Self>, heap);
        (*this).accumulated_size_
    }

    #[inline]
    pub unsafe fn ObjectSize(header: *const HeapObjectHeader) -> usize {
        let mut t_1 = rt::room!(ObjectView<0>);
        ObjectView::<0>::internal_ctor_HeapObjectHeader_ref_f0515(&raw mut t_1, header);
        ObjectView::<0>::internal_Size_const_e5911(&raw mut t_1)
    }

    #[inline]
    pub unsafe fn VisitHeapObjectHeader(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        if HeapObjectHeader::IsFree_0(header) {
            return true;
        }
        let v_1 = Self::ObjectSize(header);
        (*this).accumulated_size_ = (*this).accumulated_size_.wrapping_add(v_1);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkloadsTest_BasicFunctionality_Test {
    pub base: WorkloadsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkloadsTest_BasicFunctionality_Test_vtable {
    pub destroy: unsafe fn(*mut WorkloadsTest_BasicFunctionality_Test),
    pub delete: unsafe fn(*mut WorkloadsTest_BasicFunctionality_Test),
    pub SetUp: unsafe fn(*mut WorkloadsTest_BasicFunctionality_Test),
    pub TearDown: unsafe fn(*mut WorkloadsTest_BasicFunctionality_Test),
    pub TestBody: unsafe fn(*mut WorkloadsTest_BasicFunctionality_Test),
    pub Setup: unsafe fn(*mut WorkloadsTest_BasicFunctionality_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkloadsTest_BasicFunctionality_Test_VTABLE: rt::Const<(
    rt::VTable<WorkloadsTest_BasicFunctionality_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkloadsTest_BasicFunctionality_Test_vtable {
        destroy: WorkloadsTest_BasicFunctionality_Test::dtor,
        delete: |p0| unsafe {
            WorkloadsTest_BasicFunctionality_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WorkloadsTest_BasicFunctionality_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WorkloadsTest_BasicFunctionality_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        const { assert!(kAllocationGranularity % 4 == 0, "Allocation granularity is expected to be a multiple of 4") };
        let heap = Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base));
        let initial_object_payload_size =
            ObjectSizeCounter::GetSize(&mut ObjectSizeCounter::new(), HeapBase::raw_heap(heap as *mut HeapBase));
        // When the test starts there may already have been leaked some memory
        // on the heap, so we establish a base line.
        let base_level = initial_object_payload_size;
        let test_pages_allocated = base_level == 0;
        if test_pages_allocated {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"0ul".as_ptr(),
                    c"heap->stats_collector()->allocated_memory_size()".as_ptr(),
                    &0,
                    &StatsCollector::allocated_memory_size(HeapBase::stats_collector(heap as *mut HeapBase)),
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
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            237,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        // This allocates objects on the general heap which should add a page of
        // memory.
        let alloc32 =
            DynamicallySizedObject::Create(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base), 32);
        rt::memset_inline(alloc32 as *mut rt::c_void, 40i32, 32usize);
        let alloc64 =
            DynamicallySizedObject::Create(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base), 64);
        rt::memset_inline(alloc64 as *mut rt::c_void, 27i32, 64usize);
        let mut total: usize = 96;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"base_level + total".as_ptr(),
                c"ObjectSizeCounter().GetSize(heap->raw_heap())".as_ptr(),
                &base_level.wrapping_add(total),
                &ObjectSizeCounter::GetSize(&mut ObjectSizeCounter::new(), HeapBase::raw_heap(heap as *mut HeapBase)),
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        if test_pages_allocated {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"kPageSize * 2".as_ptr(),
                    c"heap->stats_collector()->allocated_memory_size()".as_ptr(),
                    &(kPageSize * 2),
                    &StatsCollector::allocated_memory_size(HeapBase::stats_collector(heap as *mut HeapBase)),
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
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            255,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"alloc32->Get(0)".as_ptr(),
                c"40".as_ptr(),
                &DynamicallySizedObject::Get(alloc32, 0),
                &40,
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        258,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"alloc32->Get(31)".as_ptr(),
                c"40".as_ptr(),
                &DynamicallySizedObject::Get(alloc32, 31),
                &40,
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"alloc64->Get(0)".as_ptr(),
                c"27".as_ptr(),
                &DynamicallySizedObject::Get(alloc64, 0),
                &27,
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        260,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"alloc64->Get(63)".as_ptr(),
                c"27".as_ptr(),
                &DynamicallySizedObject::Get(alloc64, 63),
                &27,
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        261,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        WorkloadsTest::ConservativeGC(this as *mut WorkloadsTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"alloc32->Get(0)".as_ptr(),
                c"40".as_ptr(),
                &DynamicallySizedObject::Get(alloc32, 0),
                &40,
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        265,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"alloc32->Get(31)".as_ptr(),
                c"40".as_ptr(),
                &DynamicallySizedObject::Get(alloc32, 31),
                &40,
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        266,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"alloc64->Get(0)".as_ptr(),
                c"27".as_ptr(),
                &DynamicallySizedObject::Get(alloc64, 0),
                &27,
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        267,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"alloc64->Get(63)".as_ptr(),
                c"27".as_ptr(),
                &DynamicallySizedObject::Get(alloc64, 63),
                &27,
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
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        268,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        WorkloadsTest::PreciseGC(this as *mut WorkloadsTest);
        let mut total: usize = 0;
        let base_level =
            ObjectSizeCounter::GetSize(&mut ObjectSizeCounter::new(), HeapBase::raw_heap(heap as *mut HeapBase));
        let test_pages_allocated = base_level == 0;
        if test_pages_allocated {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"0ul".as_ptr(),
                    c"heap->stats_collector()->allocated_memory_size()".as_ptr(),
                    &0,
                    &StatsCollector::allocated_memory_size(HeapBase::stats_collector(heap as *mut HeapBase)),
                );
                let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_34, Message);
                        rt::temp!(t_36, AssertHelper);
                        Message::ctor(t_34.p());
                        let a_35 = t_34.live() as *const Message;
                        AssertHelper::ctor(
                            t_36.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            276,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_36.live(), a_35);
                    }
                }
            }
        }
        let big: u32 = 1008;
        rt::local!(big_area, BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>);
        BasicPersistent::<DynamicallySizedObject, StrongPersistentPolicy>::ctor_DynamicallySizedObject_ptr(
            big_area,
            DynamicallySizedObject::Create(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base), big),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6a80a.p() }),
        );
        let _big_area = rt::guard(big_area);
        total = total.wrapping_add(big as usize);
        let mut persistent_count: usize = 0;
        rt::local!(persistents, [*mut BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>; 100000]);
        for i in 0..1000i32 {
            let size = 128i32.wrapping_add(i.wrapping_mul(8)) as u32;
            total = total.wrapping_add(size as usize);
            let p_37 = rt::operator_new(size_of::<BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>>())
                as *mut BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>;
            BasicPersistent::<DynamicallySizedObject, StrongPersistentPolicy>::ctor_DynamicallySizedObject_ptr(
                p_37,
                DynamicallySizedObject::Create(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base), size),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dfa8c.p() }),
            );
            let v_38 = persistent_count;
            persistent_count = v_38.wrapping_add(1);
            *(persistents as *mut *mut BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>).add(v_38) =
                p_37;
            // The allocations in the loop may trigger GC with lazy sweeping.
            Sweeper::FinishIfRunning(HeapBase::sweeper(heap as *mut HeapBase));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"base_level + total".as_ptr(),
                    c"ObjectSizeCounter().GetSize(heap->raw_heap())".as_ptr(),
                    &base_level.wrapping_add(total),
                    &ObjectSizeCounter::GetSize(
                        &mut ObjectSizeCounter::new(),
                        HeapBase::raw_heap(heap as *mut HeapBase),
                    ),
                );
                let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_39, Message);
                        rt::temp!(t_41, AssertHelper);
                        Message::ctor(t_39.p());
                        let a_40 = t_39.live() as *const Message;
                        AssertHelper::ctor(
                            t_41.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            296,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_41.live(), a_40);
                    }
                }
            }
            if test_pages_allocated {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"0ul".as_ptr(),
                        c"heap->stats_collector()->allocated_memory_size() & (kPageSize - 1)".as_ptr(),
                        &0,
                        &(StatsCollector::allocated_memory_size(HeapBase::stats_collector(heap as *mut HeapBase))
                            & (kPageSize - 1)),
                    );
                    let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_42, Message);
                            rt::temp!(t_44, AssertHelper);
                            Message::ctor(t_42.p());
                            let a_43 = t_42.live() as *const Message;
                            AssertHelper::ctor(
                                t_44.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                                299,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_44.live(), a_43);
                        }
                    }
                }
            }
        }
        let alloc32b =
            DynamicallySizedObject::Create(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base), 32);
        rt::memset_inline(alloc32b as *mut rt::c_void, 40i32, 32usize);
        let alloc64b =
            DynamicallySizedObject::Create(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base), 64);
        rt::memset_inline(alloc64b as *mut rt::c_void, 27i32, 64usize);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(alloc32b != alloc64b),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        310,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"alloc32b != alloc64b".as_ptr(),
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
        total = total.wrapping_add(96);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"base_level + total".as_ptr(),
                c"ObjectSizeCounter().GetSize(heap->raw_heap())".as_ptr(),
                &base_level.wrapping_add(total),
                &ObjectSizeCounter::GetSize(&mut ObjectSizeCounter::new(), HeapBase::raw_heap(heap as *mut HeapBase)),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        314,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        if test_pages_allocated {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"0ul".as_ptr(),
                    c"heap->stats_collector()->allocated_memory_size() & (kPageSize - 1)".as_ptr(),
                    &0,
                    &(StatsCollector::allocated_memory_size(HeapBase::stats_collector(heap as *mut HeapBase))
                        & (kPageSize - 1)),
                );
                let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_52, Message);
                        rt::temp!(t_54, AssertHelper);
                        Message::ctor(t_52.p());
                        let a_53 = t_52.live() as *const Message;
                        AssertHelper::ctor(
                            t_54.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            317,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_54.live(), a_53);
                    }
                }
            }
        }
        WorkloadsTest::PreciseGC(this as *mut WorkloadsTest);
        total = total.wrapping_sub(96);
        if test_pages_allocated {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"0ul".as_ptr(),
                    c"heap->stats_collector()->allocated_memory_size() & (kPageSize - 1)".as_ptr(),
                    &0,
                    &(StatsCollector::allocated_memory_size(HeapBase::stats_collector(heap as *mut HeapBase))
                        & (kPageSize - 1)),
                );
                let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_55, Message);
                        rt::temp!(t_57, AssertHelper);
                        Message::ctor(t_55.p());
                        let a_56 = t_55.live() as *const Message;
                        AssertHelper::ctor(
                            t_57.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            325,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_57.live(), a_56);
                    }
                }
            }
        }
        // Clear the persistent, so that the big area will be garbage collected.
        BasicPersistent::<DynamicallySizedObject, StrongPersistentPolicy>::internal_Release_c007d(big_area);
        WorkloadsTest::PreciseGC(this as *mut WorkloadsTest);
        total = total.wrapping_sub(big as usize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"base_level + total".as_ptr(),
                c"ObjectSizeCounter().GetSize(heap->raw_heap())".as_ptr(),
                &base_level.wrapping_add(total),
                &ObjectSizeCounter::GetSize(&mut ObjectSizeCounter::new(), HeapBase::raw_heap(heap as *mut HeapBase)),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        333,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        if test_pages_allocated {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"0ul".as_ptr(),
                    c"heap->stats_collector()->allocated_memory_size() & (kPageSize - 1)".as_ptr(),
                    &0,
                    &(StatsCollector::allocated_memory_size(HeapBase::stats_collector(heap as *mut HeapBase))
                        & (kPageSize - 1)),
                );
                let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_61, Message);
                        rt::temp!(t_63, AssertHelper);
                        Message::ctor(t_61.p());
                        let a_62 = t_61.live() as *const Message;
                        AssertHelper::ctor(
                            t_63.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            336,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_63.live(), a_62);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"base_level + total".as_ptr(),
                c"ObjectSizeCounter().GetSize(heap->raw_heap())".as_ptr(),
                &base_level.wrapping_add(total),
                &ObjectSizeCounter::GetSize(&mut ObjectSizeCounter::new(), HeapBase::raw_heap(heap as *mut HeapBase)),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        339,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        if test_pages_allocated {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"0ul".as_ptr(),
                    c"heap->stats_collector()->allocated_memory_size() & (kPageSize - 1)".as_ptr(),
                    &0,
                    &(StatsCollector::allocated_memory_size(HeapBase::stats_collector(heap as *mut HeapBase))
                        & (kPageSize - 1)),
                );
                let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_67, Message);
                        rt::temp!(t_69, AssertHelper);
                        Message::ctor(t_67.p());
                        let a_68 = t_67.live() as *const Message;
                        AssertHelper::ctor(
                            t_69.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            342,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_69.live(), a_68);
                    }
                }
            }
        }
        for i in 0..persistent_count {
            let p_70 =
                *(persistents as *mut *mut BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>).add(i);
            if !p_70.is_null() {
                BasicPersistent::<DynamicallySizedObject, StrongPersistentPolicy>::internal_dtor_5e6fd(p_70);
                rt::operator_delete(p_70 as *mut rt::c_void);
            }
            *(persistents as *mut *mut BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>).add(i) =
                std::ptr::null_mut::<BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>>();
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WorkloadsTest::ctor(this as *mut WorkloadsTest);
        *(this as *mut *const rt::Table) =
            &raw const WorkloadsTest_BasicFunctionality_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkloadsTest_BasicFunctionality_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkloadsTest_BasicFunctionality_Test_test_info_() {
    *WorkloadsTest_BasicFunctionality_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ae2a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WorkloadsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BasicFunctionality".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    225,
                );
                t_2.live()
            },
            GetTypeId_WorkloadsTest(),
            SuiteApiResolver::<WorkloadsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver::<WorkloadsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                225,
            ),
            unique_ptr_ae2a::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<WorkloadsTest_BasicFunctionality_Test>>(TestFactoryImpl::<
                        WorkloadsTest_BasicFunctionality_Test,
                    >::internal_new_18a3e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkloadsTest_BasicFunctionality_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WorkloadsTest::dtor(this as *mut WorkloadsTest); }
}
