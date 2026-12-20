// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/workloads-unittest.cc

use crate::include::cppgc::allocation::{
    AdditionalBytes, CanContainMixins, MakeGarbageCollectedTraitInternalAllocationDispatcher, make_garbage_collected,
    make_garbage_collected_5, make_garbage_collected_allocation_handle_4, make_garbage_collected_with_additional_bytes,
};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::member::{BasicMemberPointsBack, BasicMemberSubData, BasicMemberSuperClass};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrWorkloadsTestBasicFunctionalityTest, UniquePtrWorkloadsTestTransitionTest, allocator, make_unique,
};
use crate::lib::source_location::source_location;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::samples::cppgc::hello_world::Destroy;
use crate::src::base::logging::v8_fatal;
use crate::src::heap::cppgc_internal::globals::{ALLOCATION_GRANULARITY, AccessMode, PAGE_SIZE};
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, VisitHeapObjectHeader};
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::object_view::ObjectView;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::src::objects::string::New;
use crate::test_::unittests::copies::include::cppgc::allocation::make_garbage_collected_super_class;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_207_VALUE, SOURCE_LOCATION_IMPL_233_VALUE, SOURCE_LOCATION_IMPL_244_VALUE,
    SOURCE_LOCATION_IMPL_395_VALUE, SOURCE_LOCATION_IMPL_463_VALUE, SOURCE_LOCATION_IMPL_575_VALUE,
};
use crate::test_::unittests::copies::src::base::logging::cmp_gt_impl_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_workloads_test;
use crate::test_::unittests::heap::cppgc::heap_unittest;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkloadsTest {
    pub base: TestWithHeap,
}

impl WorkloadsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const WORKLOADS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }

    #[inline]
    pub unsafe fn conservative_gc(this: *mut Self) {
        Heap::collect_garbage(
            Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)),
            GCConfig::conservative_atomic_config(),
        );
    }

    #[inline]
    pub unsafe fn precise_gc(this: *mut Self) {
        Heap::collect_garbage(
            Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)),
            GCConfig::precise_atomic_config(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkloadsTestVtable {
    pub destroy: unsafe fn(*mut WorkloadsTest),
    pub delete: unsafe fn(*mut WorkloadsTest),
    pub set_up: unsafe fn(*mut WorkloadsTest),
    pub tear_down: unsafe fn(*mut WorkloadsTest),
    pub test_body: unsafe fn(*mut WorkloadsTest),
    pub setup: unsafe fn(*mut WorkloadsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORKLOADS_TEST_VTABLE: rt::Const<(rt::VTable<WorkloadsTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkloadsTestVtable {
        destroy: WorkloadsTest::destroy,
        delete: |p0| unsafe {
            WorkloadsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointsBack {
    pub back_pointer: BasicMemberSuperClass,
}

impl PointsBack {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { back_pointer: BasicMemberSuperClass::new() };
        *ALIVE_COUNT.p() = (*ALIVE_COUNT.p()).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { *ALIVE_COUNT.p() = (*ALIVE_COUNT.p()).wrapping_sub(1); }

    #[inline]
    pub unsafe fn set_back_pointer(this: *mut Self, back_pointer: *mut SuperClass) {
        BasicMemberSuperClass::assign_ptr(&raw mut (*this).back_pointer, back_pointer);
    }

    #[inline]
    pub unsafe fn back_pointer(this: *const Self) -> *mut SuperClass {
        BasicMemberSuperClass::to_super_class_ptr(&raw const (*this).back_pointer)
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_super_class(visitor, &raw const (*this).back_pointer);
    }
}

impl New for PointsBack {
    #[inline(always)]
    unsafe fn new() -> Self { PointsBack::new() }
}

impl Destroy for PointsBack {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { PointsBack::destroy(this) }
}

pub static ALIVE_COUNT: rt::Global<i32> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuperClass {
    pub vptr: *const rt::Table,
    pub points_back: BasicMemberPointsBack,
}

impl SuperClass {
    #[inline]
    pub unsafe fn construct(this: *mut Self, points_back: *mut PointsBack) {
        (*this).vptr = &raw const SUPER_CLASS_VTABLE.0.0.slots as *const rt::Table;
        BasicMemberPointsBack::construct(&raw mut (*this).points_back, points_back);
        PointsBack::set_back_pointer(BasicMemberPointsBack::arrow(&raw const (*this).points_back), this);
        *SUPER_CLASS_ALIVE_COUNT.p() = (*SUPER_CLASS_ALIVE_COUNT.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const SUPER_CLASS_VTABLE.0.0.slots as *const rt::Table;
        *SUPER_CLASS_ALIVE_COUNT.p() = (*SUPER_CLASS_ALIVE_COUNT.p()).wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn invoke_conservative_gc_and_expect(
        this: *mut Self,
        test: *mut WorkloadsTest,
        target: *mut Self,
        points_back: *mut PointsBack,
        super_class_count: i32,
    ) {
        WorkloadsTest::conservative_gc(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut PointsBack, *mut PointsBack>(
                &raw mut gtest_ar,
                c"points_back".as_ptr(),
                c"target->GetPointsBack()".as_ptr(),
                &raw const points_back,
                &Self::get_points_back(target),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"super_class_count".as_ptr(),
                c"SuperClass::alive_count_".as_ptr(),
                &raw const super_class_count,
                SUPER_CLASS_ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace::<PointsBack>(visitor, &raw const (*this).points_back);
    }

    #[inline]
    pub unsafe fn get_points_back(this: *const Self) -> *mut PointsBack {
        BasicMemberPointsBack::get(&raw const (*this).points_back)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuperClassVtable {
    pub destroy: unsafe fn(*mut SuperClass),
    pub delete: unsafe fn(*mut SuperClass),
    pub trace: unsafe fn(*const SuperClass, *mut Visitor),
}

pub static SUPER_CLASS_VTABLE: rt::Const<(rt::VTable<SuperClassVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SuperClassVtable {
        destroy: SuperClass::destroy,
        delete: |p0| unsafe {
            SuperClass::destroy(p0);
            GarbageCollected::<SuperClass>::operator_delete(p0 as *mut rt::c_void);
        },
        trace: SuperClass::trace,
    },
},));

pub static SUPER_CLASS_ALIVE_COUNT: rt::Global<i32> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubData {
    pub _empty: u8,
}

impl SubData {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { _empty: 0 };
        *SUB_DATA_ALIVE_COUNT.p() = (*SUB_DATA_ALIVE_COUNT.p()).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { *SUB_DATA_ALIVE_COUNT.p() = (*SUB_DATA_ALIVE_COUNT.p()).wrapping_sub(1); }
}

impl heap_unittest::New for SubData {
    #[inline(always)]
    unsafe fn new() -> Self { SubData::new() }
}

impl Destroy for SubData {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SubData::destroy(this) }
}

pub static SUB_DATA_ALIVE_COUNT: rt::Global<i32> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubClass {
    pub vptr: *const rt::Table,
    pub points_back: BasicMemberPointsBack,
    pub data: BasicMemberSubData,
}

impl SubClass {
    #[inline]
    pub unsafe fn construct(this: *mut Self, allocation_handle: *mut AllocationHandle, points_back: *mut PointsBack) {
        SuperClass::construct(this as *mut SuperClass, points_back);
        (*this).vptr = &raw const SUB_CLASS_VTABLE.0.0.slots as *const rt::Table;
        BasicMemberSubData::construct(
            &raw mut (*this).data,
            make_garbage_collected_allocation_handle_4::<SubData>(allocation_handle),
        );
        *SUB_CLASS_ALIVE_COUNT.p() = (*SUB_CLASS_ALIVE_COUNT.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *SUB_CLASS_ALIVE_COUNT.p() = (*SUB_CLASS_ALIVE_COUNT.p()).wrapping_sub(1);
        SuperClass::destroy(this as *mut SuperClass);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace::<SubData>(visitor, &raw const (*this).data);
        SuperClass::trace(this as *const SuperClass, visitor);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubClassVtable {
    pub destroy: unsafe fn(*mut SubClass),
    pub delete: unsafe fn(*mut SubClass),
    pub trace: unsafe fn(*const SubClass, *mut Visitor),
}

pub static SUB_CLASS_VTABLE: rt::Const<(rt::VTable<SubClassVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SubClassVtable {
        destroy: SubClass::destroy,
        delete: |p0| unsafe {
            SubClass::destroy(p0);
            GarbageCollected::<SuperClass>::operator_delete(p0 as *mut rt::c_void);
        },
        trace: SubClass::trace,
    },
},));

impl Destroy for SubClass {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SubClass::destroy(this) }
}

pub static SUB_CLASS_ALIVE_COUNT: rt::Global<i32> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkloadsTestTransitionTest {
    pub base: WorkloadsTest,
}

impl WorkloadsTestTransitionTest {
    pub unsafe fn test_body(this: *mut Self) {
        *ALIVE_COUNT.p() = 0;
        *SUPER_CLASS_ALIVE_COUNT.p() = 0;
        *SUB_CLASS_ALIVE_COUNT.p() = 0;
        *SUB_DATA_ALIVE_COUNT.p() = 0;
        rt::object!(
            points_back1 = BasicPersistent::<PointsBack, StrongPersistentPolicy>::construct_points_back(
                make_garbage_collected::<
                    PointsBack,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher<PointsBack, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_463_VALUE.p() })
            )
        );
        rt::object!(
            points_back2 = BasicPersistent::<PointsBack, StrongPersistentPolicy>::construct_points_back(
                make_garbage_collected::<
                    PointsBack,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher<PointsBack, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_233_VALUE.p() })
            )
        );
        rt::object!(
            super_class = BasicPersistent::<SuperClass, StrongPersistentPolicy>::construct_super_class(
                make_garbage_collected_super_class(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                    points_back1
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_207_VALUE.p() })
            )
        );
        rt::object!(
            sub_class = BasicPersistent::<SubClass, StrongPersistentPolicy>::construct_sub_class(
                make_garbage_collected_5::<
                    *mut AllocationHandle,
                    *mut BasicPersistent<PointsBack, StrongPersistentPolicy>,
                    SubClass,
                    *mut AllocationHandle,
                    *mut BasicPersistent<PointsBack, StrongPersistentPolicy>,
                >(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                    points_back2
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_244_VALUE.p() })
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"PointsBack::alive_count_".as_ptr(),
                &2,
                ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"SuperClass::alive_count_".as_ptr(),
                &2,
                SUPER_CLASS_ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SubClass::alive_count_".as_ptr(),
                &1,
                SUB_CLASS_ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SubData::alive_count_".as_ptr(),
                &1,
                SUB_DATA_ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        WorkloadsTest::precise_gc(this as *mut WorkloadsTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"PointsBack::alive_count_".as_ptr(),
                &2,
                ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"SuperClass::alive_count_".as_ptr(),
                &2,
                SUPER_CLASS_ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SubClass::alive_count_".as_ptr(),
                &1,
                SUB_CLASS_ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SubData::alive_count_".as_ptr(),
                &1,
                SUB_DATA_ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SuperClass::invoke_conservative_gc_and_expect(
            BasicPersistent::<SuperClass, StrongPersistentPolicy>::arrow(super_class),
            this as *mut WorkloadsTest,
            BasicPersistent::<SuperClass, StrongPersistentPolicy>::release(super_class),
            BasicPersistent::<PointsBack, StrongPersistentPolicy>::get(points_back1),
            2,
        );
        WorkloadsTest::precise_gc(this as *mut WorkloadsTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"PointsBack::alive_count_".as_ptr(),
                &2,
                ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SuperClass::alive_count_".as_ptr(),
                &1,
                SUPER_CLASS_ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        150,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SubClass::alive_count_".as_ptr(),
                &1,
                SUB_CLASS_ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        151,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SubData::alive_count_".as_ptr(),
                &1,
                SUB_DATA_ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<SuperClass>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"points_back1->BackPointer()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PointsBack::back_pointer(BasicPersistent::<PointsBack, StrongPersistentPolicy>::arrow(points_back1)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        153,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BasicPersistent::<PointsBack, StrongPersistentPolicy>::release(points_back1);
        WorkloadsTest::precise_gc(this as *mut WorkloadsTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"PointsBack::alive_count_".as_ptr(),
                &1,
                ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        157,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SuperClass::alive_count_".as_ptr(),
                &1,
                SUPER_CLASS_ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SubClass::alive_count_".as_ptr(),
                &1,
                SUB_CLASS_ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SubData::alive_count_".as_ptr(),
                &1,
                SUB_DATA_ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SuperClass::invoke_conservative_gc_and_expect(
            BasicPersistent::<SubClass, StrongPersistentPolicy>::arrow(sub_class) as *mut SuperClass,
            this as *mut WorkloadsTest,
            BasicPersistent::<SubClass, StrongPersistentPolicy>::release(sub_class) as *mut SuperClass,
            BasicPersistent::<PointsBack, StrongPersistentPolicy>::get(points_back2),
            1,
        );
        WorkloadsTest::precise_gc(this as *mut WorkloadsTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"PointsBack::alive_count_".as_ptr(),
                &1,
                ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SuperClass::alive_count_".as_ptr(),
                &0,
                SUPER_CLASS_ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SubClass::alive_count_".as_ptr(),
                &0,
                SUB_CLASS_ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SubData::alive_count_".as_ptr(),
                &0,
                SUB_DATA_ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<SuperClass>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"points_back2->BackPointer()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PointsBack::back_pointer(BasicPersistent::<PointsBack, StrongPersistentPolicy>::arrow(points_back2)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BasicPersistent::<PointsBack, StrongPersistentPolicy>::release(points_back2);
        WorkloadsTest::precise_gc(this as *mut WorkloadsTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"PointsBack::alive_count_".as_ptr(),
                &0,
                ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SuperClass::alive_count_".as_ptr(),
                &0,
                SUPER_CLASS_ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        174,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SubClass::alive_count_".as_ptr(),
                &0,
                SUB_CLASS_ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        175,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SubData::alive_count_".as_ptr(),
                &0,
                SUB_DATA_ALIVE_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<
                BasicPersistent<SuperClass, StrongPersistentPolicy>,
                BasicPersistent<SubClass, StrongPersistentPolicy>,
            >(&raw mut gtest_ar, c"super_class".as_ptr(), c"sub_class".as_ptr(), super_class, sub_class);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWorkloadsTestTransitionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WorkloadsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Transition".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_workloads_test(),
            SuiteApiResolver::<WorkloadsTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<WorkloadsTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                121,
            ),
            UniquePtrWorkloadsTestTransitionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WorkloadsTestTransitionTest>>(
                    TestFactoryImplVtable::<WorkloadsTestTransitionTest>::new_workloads_test_transition_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkloadsTestTransitionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WorkloadsTest::construct(this as *mut WorkloadsTest);
        *(this as *mut *const rt::Table) =
            &raw const WORKLOADS_TEST_TRANSITION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WorkloadsTest::destroy(this as *mut WorkloadsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkloadsTestTransitionTestVtable {
    pub destroy: unsafe fn(*mut WorkloadsTestTransitionTest),
    pub delete: unsafe fn(*mut WorkloadsTestTransitionTest),
    pub set_up: unsafe fn(*mut WorkloadsTestTransitionTest),
    pub tear_down: unsafe fn(*mut WorkloadsTestTransitionTest),
    pub test_body: unsafe fn(*mut WorkloadsTestTransitionTest),
    pub setup: unsafe fn(*mut WorkloadsTestTransitionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORKLOADS_TEST_TRANSITION_TEST_VTABLE: rt::Const<(rt::VTable<WorkloadsTestTransitionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkloadsTestTransitionTestVtable {
            destroy: WorkloadsTestTransitionTest::destroy,
            delete: |p0| unsafe {
                WorkloadsTestTransitionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WorkloadsTestTransitionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DynamicallySizedObject {
    pub _empty: u8,
}

impl DynamicallySizedObject {
    #[inline]
    pub unsafe fn create(allocation_handle: *mut AllocationHandle, size: u32) -> *mut Self {
        let _cmp = cmp_gt_impl_u32(size, size_of::<Self>());
        rt::check!(_cmp, v8_fatal, c"size > sizeof(DynamicallySizedObject)");
        make_garbage_collected_with_additional_bytes::<Self>(
            allocation_handle,
            AdditionalBytes::new(size.wrapping_sub(size_of::<Self>() as u32)),
        )
    }

    #[inline]
    pub unsafe fn get(this: *mut Self, i: i32) -> u8 { *(this as *mut u8).offset(i as isize) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeCounter {
    pub accumulated_size: usize,
}

impl ObjectSizeCounter {
    #[inline]
    pub unsafe fn new() -> Self { Self { accumulated_size: 0 } }

    #[inline]
    pub unsafe fn get_size(this: *mut Self, heap: *mut RawHeap) -> usize {
        HeapVisitor::<Self>::traverse(this as *mut HeapVisitor<Self>, heap);
        (*this).accumulated_size
    }

    #[inline]
    pub unsafe fn object_size(header: *const HeapObjectHeader) -> usize {
        let mut t = rt::room!(ObjectView<{ AccessMode::NonAtomic as u8 }>);
        ObjectView::<{ AccessMode::NonAtomic as u8 }>::construct(&raw mut t, header);
        ObjectView::<{ AccessMode::NonAtomic as u8 }>::size(&raw mut t)
    }

    #[inline]
    pub unsafe fn visit_heap_object_header(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        if HeapObjectHeader::is_free::<{ AccessMode::NonAtomic as u8 }>(header) {
            return true;
        }
        let v = Self::object_size(header);
        (*this).accumulated_size = (*this).accumulated_size.wrapping_add(v);
        true
    }
}

impl VisitHeapObjectHeader for ObjectSizeCounter {
    #[inline(always)]
    unsafe fn visit_heap_object_header(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        ObjectSizeCounter::visit_heap_object_header(this, header)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkloadsTestBasicFunctionalityTest {
    pub base: WorkloadsTest,
}

impl WorkloadsTestBasicFunctionalityTest {
    pub unsafe fn test_body(this: *mut Self) {
        const { assert!(ALLOCATION_GRANULARITY % 4 == 0, "Allocation granularity is expected to be a multiple of 4") };
        let heap = Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base));
        let initial_object_payload_size =
            ObjectSizeCounter::get_size(&mut ObjectSizeCounter::new(), HeapBase::raw_heap(heap as *mut HeapBase));
        // When the test starts there may already have been leaked some memory
        // on the heap, so we establish a base line.
        let base_level = initial_object_payload_size;
        let test_pages_allocated = base_level == 0;
        if test_pages_allocated {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"0ul".as_ptr(),
                    c"heap->stats_collector()->allocated_memory_size()".as_ptr(),
                    &0,
                    &StatsCollector::allocated_memory_size(HeapBase::stats_collector(heap as *mut HeapBase)),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            237,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // This allocates objects on the general heap which should add a page of
        // memory.
        let alloc32 =
            DynamicallySizedObject::create(TestWithHeap::get_allocation_handle(&raw const (*this).base.base), 32);
        rt::memset_inline(alloc32 as *mut rt::c_void, 40i32, 32usize);
        let alloc64 =
            DynamicallySizedObject::create(TestWithHeap::get_allocation_handle(&raw const (*this).base.base), 64);
        rt::memset_inline(alloc64 as *mut rt::c_void, 27i32, 64usize);
        let mut total: usize = 96;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"base_level + total".as_ptr(),
                c"ObjectSizeCounter().GetSize(heap->raw_heap())".as_ptr(),
                &base_level.wrapping_add(total),
                &ObjectSizeCounter::get_size(&mut ObjectSizeCounter::new(), HeapBase::raw_heap(heap as *mut HeapBase)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        if test_pages_allocated {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"kPageSize * 2".as_ptr(),
                    c"heap->stats_collector()->allocated_memory_size()".as_ptr(),
                    &(PAGE_SIZE * 2),
                    &StatsCollector::allocated_memory_size(HeapBase::stats_collector(heap as *mut HeapBase)),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            255,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"alloc32->Get(0)".as_ptr(),
                c"40".as_ptr(),
                &DynamicallySizedObject::get(alloc32, 0),
                &40,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        258,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"alloc32->Get(31)".as_ptr(),
                c"40".as_ptr(),
                &DynamicallySizedObject::get(alloc32, 31),
                &40,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"alloc64->Get(0)".as_ptr(),
                c"27".as_ptr(),
                &DynamicallySizedObject::get(alloc64, 0),
                &27,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        260,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"alloc64->Get(63)".as_ptr(),
                c"27".as_ptr(),
                &DynamicallySizedObject::get(alloc64, 63),
                &27,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        261,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        WorkloadsTest::conservative_gc(this as *mut WorkloadsTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"alloc32->Get(0)".as_ptr(),
                c"40".as_ptr(),
                &DynamicallySizedObject::get(alloc32, 0),
                &40,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        265,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"alloc32->Get(31)".as_ptr(),
                c"40".as_ptr(),
                &DynamicallySizedObject::get(alloc32, 31),
                &40,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        266,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"alloc64->Get(0)".as_ptr(),
                c"27".as_ptr(),
                &DynamicallySizedObject::get(alloc64, 0),
                &27,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        267,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"alloc64->Get(63)".as_ptr(),
                c"27".as_ptr(),
                &DynamicallySizedObject::get(alloc64, 63),
                &27,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        268,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        WorkloadsTest::precise_gc(this as *mut WorkloadsTest);
        let mut total: usize = 0;
        let base_level =
            ObjectSizeCounter::get_size(&mut ObjectSizeCounter::new(), HeapBase::raw_heap(heap as *mut HeapBase));
        let test_pages_allocated = base_level == 0;
        if test_pages_allocated {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"0ul".as_ptr(),
                    c"heap->stats_collector()->allocated_memory_size()".as_ptr(),
                    &0,
                    &StatsCollector::allocated_memory_size(HeapBase::stats_collector(heap as *mut HeapBase)),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            276,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        let big: u32 = 1008;
        rt::object!(
            big_area =
                BasicPersistent::<DynamicallySizedObject, StrongPersistentPolicy>::construct_dynamically_sized_object(
                    DynamicallySizedObject::create(
                        TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                        big
                    ),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_395_VALUE.p() })
                )
        );
        total = total.wrapping_add(big as usize);
        let mut persistent_count: usize = 0;
        rt::local!(persistents, [*mut BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>; 100000]);
        for i in 0..1000i32 {
            let size = (128 + i * 8) as u32;
            total = total.wrapping_add(size as usize);
            let p = rt::operator_new(size_of::<BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>>())
                as *mut BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>;
            BasicPersistent::<DynamicallySizedObject, StrongPersistentPolicy>::construct_dynamically_sized_object(
                p,
                DynamicallySizedObject::create(TestWithHeap::get_allocation_handle(&raw const (*this).base.base), size),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_575_VALUE.p() }),
            );
            let v = persistent_count;
            persistent_count = v.wrapping_add(1);
            *(persistents as *mut *mut BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>).add(v) = p;
            // The allocations in the loop may trigger GC with lazy sweeping.
            Sweeper::finish_if_running(HeapBase::sweeper(heap as *mut HeapBase));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"base_level + total".as_ptr(),
                    c"ObjectSizeCounter().GetSize(heap->raw_heap())".as_ptr(),
                    &base_level.wrapping_add(total),
                    &ObjectSizeCounter::get_size(
                        &mut ObjectSizeCounter::new(),
                        HeapBase::raw_heap(heap as *mut HeapBase),
                    ),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            296,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            if test_pages_allocated {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"0ul".as_ptr(),
                        c"heap->stats_collector()->allocated_memory_size() & (kPageSize - 1)".as_ptr(),
                        &0,
                        &(StatsCollector::allocated_memory_size(HeapBase::stats_collector(heap as *mut HeapBase))
                            & (PAGE_SIZE - 1)),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                                299,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
        }
        let alloc32b =
            DynamicallySizedObject::create(TestWithHeap::get_allocation_handle(&raw const (*this).base.base), 32);
        rt::memset_inline(alloc32b as *mut rt::c_void, 40i32, 32usize);
        let alloc64b =
            DynamicallySizedObject::create(TestWithHeap::get_allocation_handle(&raw const (*this).base.base), 64);
        rt::memset_inline(alloc64b as *mut rt::c_void, 27i32, 64usize);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(alloc32b != alloc64b),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        310,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"alloc32b != alloc64b".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        total = total.wrapping_add(96);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"base_level + total".as_ptr(),
                c"ObjectSizeCounter().GetSize(heap->raw_heap())".as_ptr(),
                &base_level.wrapping_add(total),
                &ObjectSizeCounter::get_size(&mut ObjectSizeCounter::new(), HeapBase::raw_heap(heap as *mut HeapBase)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        314,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        if test_pages_allocated {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"0ul".as_ptr(),
                    c"heap->stats_collector()->allocated_memory_size() & (kPageSize - 1)".as_ptr(),
                    &0,
                    &(StatsCollector::allocated_memory_size(HeapBase::stats_collector(heap as *mut HeapBase))
                        & (PAGE_SIZE - 1)),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            317,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        WorkloadsTest::precise_gc(this as *mut WorkloadsTest);
        total = total.wrapping_sub(96);
        if test_pages_allocated {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"0ul".as_ptr(),
                    c"heap->stats_collector()->allocated_memory_size() & (kPageSize - 1)".as_ptr(),
                    &0,
                    &(StatsCollector::allocated_memory_size(HeapBase::stats_collector(heap as *mut HeapBase))
                        & (PAGE_SIZE - 1)),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            325,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // Clear the persistent, so that the big area will be garbage collected.
        BasicPersistent::<DynamicallySizedObject, StrongPersistentPolicy>::release(big_area);
        WorkloadsTest::precise_gc(this as *mut WorkloadsTest);
        total = total.wrapping_sub(big as usize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"base_level + total".as_ptr(),
                c"ObjectSizeCounter().GetSize(heap->raw_heap())".as_ptr(),
                &base_level.wrapping_add(total),
                &ObjectSizeCounter::get_size(&mut ObjectSizeCounter::new(), HeapBase::raw_heap(heap as *mut HeapBase)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        333,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        if test_pages_allocated {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"0ul".as_ptr(),
                    c"heap->stats_collector()->allocated_memory_size() & (kPageSize - 1)".as_ptr(),
                    &0,
                    &(StatsCollector::allocated_memory_size(HeapBase::stats_collector(heap as *mut HeapBase))
                        & (PAGE_SIZE - 1)),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            336,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"base_level + total".as_ptr(),
                c"ObjectSizeCounter().GetSize(heap->raw_heap())".as_ptr(),
                &base_level.wrapping_add(total),
                &ObjectSizeCounter::get_size(&mut ObjectSizeCounter::new(), HeapBase::raw_heap(heap as *mut HeapBase)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                        339,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        if test_pages_allocated {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"0ul".as_ptr(),
                    c"heap->stats_collector()->allocated_memory_size() & (kPageSize - 1)".as_ptr(),
                    &0,
                    &(StatsCollector::allocated_memory_size(HeapBase::stats_collector(heap as *mut HeapBase))
                        & (PAGE_SIZE - 1)),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                            342,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        for i in 0..persistent_count {
            let p = *(persistents as *mut *mut BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>).add(i);
            if !p.is_null() {
                BasicPersistent::<DynamicallySizedObject, StrongPersistentPolicy>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            *(persistents as *mut *mut BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>).add(i) =
                std::ptr::null_mut::<BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>>();
        }
    }
}

pub static WORKLOADS_TEST_BASIC_FUNCTIONALITY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_workloads_test_basic_functionality_test_test_info() {
    *WORKLOADS_TEST_BASIC_FUNCTIONALITY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWorkloadsTestBasicFunctionalityTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WorkloadsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BasicFunctionality".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_workloads_test(),
            SuiteApiResolver::<WorkloadsTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver::<WorkloadsTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc".as_ptr(),
                225,
            ),
            UniquePtrWorkloadsTestBasicFunctionalityTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WorkloadsTestBasicFunctionalityTest>>(TestFactoryImplVtable::<WorkloadsTestBasicFunctionalityTest>::new_workloads_test_basic_functionality_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkloadsTestBasicFunctionalityTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WorkloadsTest::construct(this as *mut WorkloadsTest);
        *(this as *mut *const rt::Table) =
            &raw const WORKLOADS_TEST_BASIC_FUNCTIONALITY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WorkloadsTest::destroy(this as *mut WorkloadsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkloadsTestBasicFunctionalityTestVtable {
    pub destroy: unsafe fn(*mut WorkloadsTestBasicFunctionalityTest),
    pub delete: unsafe fn(*mut WorkloadsTestBasicFunctionalityTest),
    pub set_up: unsafe fn(*mut WorkloadsTestBasicFunctionalityTest),
    pub tear_down: unsafe fn(*mut WorkloadsTestBasicFunctionalityTest),
    pub test_body: unsafe fn(*mut WorkloadsTestBasicFunctionalityTest),
    pub setup: unsafe fn(*mut WorkloadsTestBasicFunctionalityTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORKLOADS_TEST_BASIC_FUNCTIONALITY_TEST_VTABLE: rt::Const<(
    rt::VTable<WorkloadsTestBasicFunctionalityTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkloadsTestBasicFunctionalityTestVtable {
        destroy: WorkloadsTestBasicFunctionalityTest::destroy,
        delete: |p0| unsafe {
            WorkloadsTestBasicFunctionalityTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WorkloadsTestBasicFunctionalityTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
