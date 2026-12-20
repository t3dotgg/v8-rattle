// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/workloads-unittest.cc

use crate::include::cppgc::allocation::AdditionalBytes;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::heap::cppgc_internal::globals::kPageSize;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::object_view::ObjectView_0;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_DynamicallySizedObject, MakeGarbageCollected_PointsBack, MakeGarbageCollected_SubClass_7990,
    MakeGarbageCollected_SubData, MakeGarbageCollected_SuperClass_50b5,
};
use crate::test_::unittests::copies::include::cppgc::garbage_collected::GarbageCollected_SuperClass;
use crate::test_::unittests::copies::include::cppgc::member::{
    BasicMember_PointsBack_77e0, BasicMember_SubData_7dce, BasicMember_SuperClass_223c,
};
use crate::test_::unittests::copies::include::cppgc::persistent::{
    BasicPersistent_2344, BasicPersistent_PointsBack_6ce3, BasicPersistent_SubClass_StrongPersistentPolicy,
    BasicPersistent_SuperClass_5a92,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_6d5d, make_unique_a93d, unique_ptr_ae2a, unique_ptr_b6a5,
};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_31a40, __Cr_source_location___impl_value_6a80a,
    __Cr_source_location___impl_value_72d35, __Cr_source_location___impl_value_c5ae5,
    __Cr_source_location___impl_value_c95f4, __Cr_source_location___impl_value_dfa8c,
};
use crate::test_::unittests::copies::src::base::logging::CmpGTImpl_u32_usize;
use crate::test_::unittests::copies::src::heap::cppgc_internal::heap_visitor::HeapVisitor_ObjectSizeCounter;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_WorkloadsTest, SuiteApiResolver_WorkloadsTest,
};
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
    CodeLocation, TestFactoryBase,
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
        let this = Self { back_pointer_: BasicMember_SuperClass_223c::new() };
        *PointsBack_alive_count_.p() = (*PointsBack_alive_count_.p()).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *PointsBack_alive_count_.p() = (*PointsBack_alive_count_.p()).wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn SetBackPointer(this: *mut Self, back_pointer: *mut SuperClass) {
        BasicMember_SuperClass_223c::op_assign(&raw mut (*this).back_pointer_, back_pointer);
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
            GarbageCollected_SuperClass::op_delete(p0 as *mut rt::c_void);
        },
        Trace: SuperClass::Trace,
    },
},));

impl SuperClass {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, points_back: *mut PointsBack) {
        (*this).vptr = &raw const SuperClass_VTABLE.0.0.slots as *const rt::Table;
        BasicMember_PointsBack_77e0::ctor(&raw mut (*this).points_back_, points_back);
        PointsBack::SetBackPointer(BasicMember_PointsBack_77e0::op_arrow(&raw const (*this).points_back_), this);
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
            EqHelper::Compare_PointsBack_ptr_PointsBack_ptr(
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
        BasicMember_PointsBack_77e0::Get(&raw const (*this).points_back_)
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
            GarbageCollected_SuperClass::op_delete(p0 as *mut rt::c_void);
        },
        Trace: SubClass::Trace,
    },
},));

impl SubClass {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocation_handle: *mut AllocationHandle, points_back: *mut PointsBack) {
        SuperClass::ctor(this as *mut SuperClass, points_back);
        (*this).vptr = &raw const SubClass_VTABLE.0.0.slots as *const rt::Table;
        BasicMember_SubData_7dce::ctor(&raw mut (*this).data_, MakeGarbageCollected_SubData(allocation_handle));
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
        let mut points_back1 = rt::room!(BasicPersistent_PointsBack_6ce3);
        BasicPersistent_PointsBack_6ce3::ctor(
            &raw mut points_back1,
            MakeGarbageCollected_PointsBack(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c5ae5.p() }),
        );
        let _points_back1 = rt::guard(&raw mut points_back1);
        let mut points_back2 = rt::room!(BasicPersistent_PointsBack_6ce3);
        BasicPersistent_PointsBack_6ce3::ctor(
            &raw mut points_back2,
            MakeGarbageCollected_PointsBack(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c95f4.p() }),
        );
        let _points_back2 = rt::guard(&raw mut points_back2);
        let mut super_class = rt::room!(BasicPersistent_SuperClass_5a92);
        BasicPersistent_SuperClass_5a92::ctor(
            &raw mut super_class,
            MakeGarbageCollected_SuperClass_50b5(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                &raw mut points_back1,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_72d35.p() }),
        );
        let _super_class = rt::guard(&raw mut super_class);
        let mut sub_class = rt::room!(BasicPersistent_SubClass_StrongPersistentPolicy);
        BasicPersistent_SubClass_StrongPersistentPolicy::ctor(
            &raw mut sub_class,
            MakeGarbageCollected_SubClass_7990(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                &raw mut points_back2,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_31a40.p() }),
        );
        let _sub_class = rt::guard(&raw mut sub_class);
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
            BasicPersistent_SuperClass_5a92::op_arrow(&raw const super_class),
            this as *mut WorkloadsTest,
            BasicPersistent_SuperClass_5a92::Release(&raw mut super_class),
            BasicPersistent_PointsBack_6ce3::Get(&raw const points_back1),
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
            EqHelper::Compare_SuperClass(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"points_back1->BackPointer()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PointsBack::BackPointer(BasicPersistent_PointsBack_6ce3::op_arrow(&raw const points_back1)),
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
        BasicPersistent_PointsBack_6ce3::Release(&raw mut points_back1);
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
            BasicPersistent_SubClass_StrongPersistentPolicy::op_arrow(&raw const sub_class) as *mut SuperClass,
            this as *mut WorkloadsTest,
            BasicPersistent_SubClass_StrongPersistentPolicy::Release(&raw mut sub_class) as *mut SuperClass,
            BasicPersistent_PointsBack_6ce3::Get(&raw const points_back2),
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
            EqHelper::Compare_SuperClass(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"points_back2->BackPointer()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PointsBack::BackPointer(BasicPersistent_PointsBack_6ce3::op_arrow(&raw const points_back2)),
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
        BasicPersistent_PointsBack_6ce3::Release(&raw mut points_back2);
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
                &raw const super_class,
                &raw const sub_class,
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b6a5);
        string::ctor_0(t_1.p(), c"WorkloadsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Transition".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    121,
                );
                t_2.live()
            },
            GetTypeId_WorkloadsTest(),
            SuiteApiResolver_WorkloadsTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver_WorkloadsTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                121,
            ),
            unique_ptr_b6a5::release({
                *t_4.p() = make_unique_a93d();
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
        HeapVisitor_ObjectSizeCounter::Traverse(this as *mut HeapVisitor_ObjectSizeCounter, heap);
        (*this).accumulated_size_
    }

    #[inline]
    pub unsafe fn ObjectSize(header: *const HeapObjectHeader) -> usize {
        let mut t_1 = rt::room!(ObjectView_0);
        ObjectView_0::ctor(&raw mut t_1, header);
        ObjectView_0::Size(&raw mut t_1)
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
        let heap = Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base));
        let initial_object_payload_size =
            ObjectSizeCounter::GetSize(&mut ObjectSizeCounter::new(), HeapBase::raw_heap(heap as *mut HeapBase));
        // When the test starts there may already have been leaked some memory
        // on the heap, so we establish a base line.
        let base_level = initial_object_payload_size;
        let test_pages_allocated: bool = base_level == 0;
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
        let test_pages_allocated: bool = base_level == 0;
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
        let mut big_area = rt::room!(BasicPersistent_2344);
        BasicPersistent_2344::ctor(
            &raw mut big_area,
            DynamicallySizedObject::Create(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base), big),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6a80a.p() }),
        );
        let _big_area = rt::guard(&raw mut big_area);
        total = total.wrapping_add(big as usize);
        let mut persistent_count: usize = 0;
        rt::large!(persistents, [*mut BasicPersistent_2344; 100000]);
        for i in 0..1000i32 {
            let size = 128i32.wrapping_add(i.wrapping_mul(8)) as u32;
            total = total.wrapping_add(size as usize);
            let p_37 = rt::operator_new(size_of::<BasicPersistent_2344>()) as *mut BasicPersistent_2344;
            BasicPersistent_2344::ctor(
                p_37,
                DynamicallySizedObject::Create(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base), size),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dfa8c.p() }),
            );
            let v_38 = persistent_count;
            persistent_count = v_38.wrapping_add(1);
            *(persistents as *mut *mut BasicPersistent_2344).add(v_38) = p_37;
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
                    rt::temp!(t_48, string);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            __size_: 53,
                        },
                        310,
                        string::to_string_view({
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
        BasicPersistent_2344::Release(&raw mut big_area);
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
            let p_70 = *(persistents as *mut *mut BasicPersistent_2344).add(i);
            if !p_70.is_null() {
                BasicPersistent_2344::dtor(p_70);
                rt::operator_delete(p_70 as *mut rt::c_void);
            }
            *(persistents as *mut *mut BasicPersistent_2344).add(i) = std::ptr::null_mut::<BasicPersistent_2344>();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ae2a);
        string::ctor_0(t_1.p(), c"WorkloadsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BasicFunctionality".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    225,
                );
                t_2.live()
            },
            GetTypeId_WorkloadsTest(),
            SuiteApiResolver_WorkloadsTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver_WorkloadsTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                225,
            ),
            unique_ptr_ae2a::release({
                *t_4.p() = make_unique_6d5d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkloadsTest_BasicFunctionality_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WorkloadsTest::dtor(this as *mut WorkloadsTest); }
}
