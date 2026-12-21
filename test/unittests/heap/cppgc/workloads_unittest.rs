// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/workloads-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::{
    AdditionalBytes, New, New_2, make_garbage_collected, make_garbage_collected_4,
    make_garbage_collected_allocation_handle, make_garbage_collected_with_additional_bytes,
};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, StrongPersistentPolicy};
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::trace_trait::DynTrace;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrWorkloadsTestBasicFunctionalityTest, UniquePtrWorkloadsTestTransitionTest, allocator, make_unique,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::opaque::{StrongMemberTag, WeakMemberTag};
use crate::src::base::logging::v8_fatal;
use crate::src::heap::cppgc_internal::globals::{ALLOCATION_GRANULARITY, AccessMode, PAGE_SIZE};
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::object_view::ObjectView;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_103_VALUE, SOURCE_LOCATION_IMPL_187_VALUE, SOURCE_LOCATION_IMPL_189_VALUE,
    SOURCE_LOCATION_IMPL_390_VALUE, SOURCE_LOCATION_IMPL_441_VALUE, SOURCE_LOCATION_IMPL_517_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_workloads_test;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_eq_6,
    expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkloadsTest {
    pub base: TestWithHeap,
}

rt::derives!(WorkloadsTest, base: TestWithHeap);

impl WorkloadsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WORKLOADS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }

    #[inline]
    pub unsafe fn conservative_gc(&self) {
        Heap::from_mut(self.get_heap()).collect_garbage(GCConfig::conservative_atomic_config());
    }

    #[inline]
    pub unsafe fn precise_gc(&self) {
        Heap::from_mut(self.get_heap()).collect_garbage(GCConfig::precise_atomic_config());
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
    type_info: ptr::null(),
    slots: WorkloadsTestVtable {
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
pub struct PointsBack {
    pub back_pointer: BasicMember<SuperClass, WeakMemberTag, DijkstraWriteBarrierPolicy>,
}

impl PointsBack {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { back_pointer: BasicMember::new() };
        *ALIVE_COUNT.p().m() = (*ALIVE_COUNT.p()).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { *ALIVE_COUNT.p().m() = (*ALIVE_COUNT.p()).wrapping_sub(1); }

    #[inline]
    pub unsafe fn set_back_pointer(&self, back_pointer: Ptr<SuperClass>) { self.back_pointer.assign_ptr(back_pointer); }

    #[inline]
    pub unsafe fn back_pointer(&self) -> Ptr<SuperClass> { self.back_pointer.to_ptr() }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace_super_class(self.back_pointer.p()); }
}

rt::forward!(PointsBack as New: new() -> Self = Self::new);

pub static ALIVE_COUNT: rt::Global<i32> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuperClass {
    pub vptr: Ptr<rt::Table>,
    pub points_back: BasicMember<PointsBack, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl SuperClass {
    #[inline]
    pub unsafe fn construct(&self, points_back: Ptr<PointsBack>) {
        self.m().vptr = Ptr::new(rt::table!(SUPER_CLASS_VTABLE));
        self.points_back.construct(points_back);
        self.points_back.set_back_pointer(self.p());
        *SUPER_CLASS_ALIVE_COUNT.p().m() = (*SUPER_CLASS_ALIVE_COUNT.p()).wrapping_add(1);
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<SuperClassVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SUPER_CLASS_VTABLE));
        *SUPER_CLASS_ALIVE_COUNT.p().m() = (*SUPER_CLASS_ALIVE_COUNT.p()).wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn invoke_conservative_gc_and_expect(
        &self,
        test: Ptr<WorkloadsTest>,
        target: Ptr<Self>,
        points_back: Ptr<PointsBack>,
        super_class_count: i32,
    ) {
        test.conservative_gc();
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<PointsBack>, Ptr<PointsBack>, ()>(c"points_back".p(), c"target->GetPointsBack()".p(), points_back.p(), Ptr::to(&mut target.get_points_back())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/workloads-unittest.cc".p(),
                        71,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(
            super_class_count.p(),
            SUPER_CLASS_ALIVE_COUNT.p(),
            i32,
            i32,
            c"super_class_count",
            c"SuperClass::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            72
        );
    }

    #[inline(always)]
    pub unsafe fn dyn_trace(&self, visitor: Ptr<Visitor>) {
        ((*self.p().cast::<Ptr<SuperClassVtable>>()).trace)(self.p().raw(), visitor.raw())
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace(self.points_back.p()); }

    #[inline]
    pub unsafe fn get_points_back(&self) -> Ptr<PointsBack> { self.points_back.get() }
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
    type_info: ptr::null(),
    slots: SuperClassVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<SuperClass>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
    },
},));

rt::derives!(SuperClass as GarbageCollected<SuperClass>);

rt::forward!(SuperClass as DynTrace: dyn_trace(&self, visitor: Ptr<Visitor>) = Self::dyn_trace);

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
        *SUB_DATA_ALIVE_COUNT.p().m() = (*SUB_DATA_ALIVE_COUNT.p()).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { *SUB_DATA_ALIVE_COUNT.p().m() = (*SUB_DATA_ALIVE_COUNT.p()).wrapping_sub(1); }
}

rt::forward!(SubData as New_2: new() -> Self = Self::new);

pub static SUB_DATA_ALIVE_COUNT: rt::Global<i32> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubClass {
    pub vptr: Ptr<rt::Table>,
    pub points_back: BasicMember<PointsBack, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub data: BasicMember<SubData, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl SubClass {
    #[inline]
    pub unsafe fn construct(&self, allocation_handle: Ptr<AllocationHandle>, points_back: Ptr<PointsBack>) {
        SuperClass::construct(self, points_back);
        self.m().vptr = Ptr::new(rt::table!(SUB_CLASS_VTABLE));
        self.data.construct(make_garbage_collected::<SubData>(allocation_handle));
        *SUB_CLASS_ALIVE_COUNT.p().m() = (*SUB_CLASS_ALIVE_COUNT.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *SUB_CLASS_ALIVE_COUNT.p().m() = (*SUB_CLASS_ALIVE_COUNT.p()).wrapping_sub(1);
        SuperClass::destroy(self);
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace(self.data.p());
        SuperClass::trace(self, visitor);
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
    type_info: ptr::null(),
    slots: SubClassVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<SuperClass>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
    },
},));

rt::derives!(SubClass as SuperClass);

pub static SUB_CLASS_ALIVE_COUNT: rt::Global<i32> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkloadsTestTransitionTest {
    pub base: WorkloadsTest,
}

rt::derives!(WorkloadsTestTransitionTest, base: WorkloadsTest);

impl WorkloadsTestTransitionTest {
    pub unsafe fn test_body(&self) {
        *ALIVE_COUNT.p().m() = 0;
        *SUPER_CLASS_ALIVE_COUNT.p().m() = 0;
        *SUB_CLASS_ALIVE_COUNT.p().m() = 0;
        *SUB_DATA_ALIVE_COUNT.p().m() = 0;
        rt::object!(
            points_back1 = BasicPersistent::<PointsBack, StrongPersistentPolicy>::construct_points_back(
                make_garbage_collected::<PointsBack>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_441_VALUE.p() })
            )
        );
        rt::object!(
            points_back2 = BasicPersistent::<PointsBack, StrongPersistentPolicy>::construct_points_back(
                make_garbage_collected::<PointsBack>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_517_VALUE.p() })
            )
        );
        rt::object!(
            super_class = BasicPersistent::<SuperClass, StrongPersistentPolicy>::construct_super_class(
                make_garbage_collected_4::<SuperClass, _, _>(self.get_allocation_handle(), points_back1),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_187_VALUE.p() })
            )
        );
        rt::object!(
            sub_class = BasicPersistent::<SubClass, StrongPersistentPolicy>::construct_sub_class(
                make_garbage_collected_allocation_handle::<SubClass, _, _, _, _>(
                    self.get_allocation_handle(),
                    self.get_allocation_handle(),
                    points_back2
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_189_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 2),
            ALIVE_COUNT.p(),
            i32,
            i32,
            c"2",
            c"PointsBack::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            135
        );
        expect_eq!(
            Ptr::to(&mut 2),
            SUPER_CLASS_ALIVE_COUNT.p(),
            i32,
            i32,
            c"2",
            c"SuperClass::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            136
        );
        expect_eq!(
            Ptr::to(&mut 1),
            SUB_CLASS_ALIVE_COUNT.p(),
            i32,
            i32,
            c"1",
            c"SubClass::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            137
        );
        expect_eq!(
            Ptr::to(&mut 1),
            SUB_DATA_ALIVE_COUNT.p(),
            i32,
            i32,
            c"1",
            c"SubData::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            138
        );
        self.precise_gc();
        expect_eq!(
            Ptr::to(&mut 2),
            ALIVE_COUNT.p(),
            i32,
            i32,
            c"2",
            c"PointsBack::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            141
        );
        expect_eq!(
            Ptr::to(&mut 2),
            SUPER_CLASS_ALIVE_COUNT.p(),
            i32,
            i32,
            c"2",
            c"SuperClass::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            142
        );
        expect_eq!(
            Ptr::to(&mut 1),
            SUB_CLASS_ALIVE_COUNT.p(),
            i32,
            i32,
            c"1",
            c"SubClass::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            143
        );
        expect_eq!(
            Ptr::to(&mut 1),
            SUB_DATA_ALIVE_COUNT.p(),
            i32,
            i32,
            c"1",
            c"SubData::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            144
        );
        super_class.invoke_conservative_gc_and_expect(self.p().cast(), super_class.release(), points_back1.get(), 2);
        self.precise_gc();
        expect_eq!(
            Ptr::to(&mut 2),
            ALIVE_COUNT.p(),
            i32,
            i32,
            c"2",
            c"PointsBack::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            149
        );
        expect_eq!(
            Ptr::to(&mut 1),
            SUPER_CLASS_ALIVE_COUNT.p(),
            i32,
            i32,
            c"1",
            c"SuperClass::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            150
        );
        expect_eq!(
            Ptr::to(&mut 1),
            SUB_CLASS_ALIVE_COUNT.p(),
            i32,
            i32,
            c"1",
            c"SubClass::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            151
        );
        expect_eq!(
            Ptr::to(&mut 1),
            SUB_DATA_ALIVE_COUNT.p(),
            i32,
            i32,
            c"1",
            c"SubData::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            152
        );
        expect_eq_6!(
            Ptr::null(),
            points_back1.back_pointer(),
            SuperClass,
            c"points_back1->BackPointer()",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            153
        );
        points_back1.release();
        self.precise_gc();
        expect_eq!(
            Ptr::to(&mut 1),
            ALIVE_COUNT.p(),
            i32,
            i32,
            c"1",
            c"PointsBack::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            157
        );
        expect_eq!(
            Ptr::to(&mut 1),
            SUPER_CLASS_ALIVE_COUNT.p(),
            i32,
            i32,
            c"1",
            c"SuperClass::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            158
        );
        expect_eq!(
            Ptr::to(&mut 1),
            SUB_CLASS_ALIVE_COUNT.p(),
            i32,
            i32,
            c"1",
            c"SubClass::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            159
        );
        expect_eq!(
            Ptr::to(&mut 1),
            SUB_DATA_ALIVE_COUNT.p(),
            i32,
            i32,
            c"1",
            c"SubData::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            160
        );
        sub_class.invoke_conservative_gc_and_expect(self.p().cast(), sub_class.release().cast(), points_back2.get(), 1);
        self.precise_gc();
        expect_eq!(
            Ptr::to(&mut 1),
            ALIVE_COUNT.p(),
            i32,
            i32,
            c"1",
            c"PointsBack::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            165
        );
        expect_eq!(
            Ptr::to(&mut 0),
            SUPER_CLASS_ALIVE_COUNT.p(),
            i32,
            i32,
            c"0",
            c"SuperClass::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            166
        );
        expect_eq!(
            Ptr::to(&mut 0),
            SUB_CLASS_ALIVE_COUNT.p(),
            i32,
            i32,
            c"0",
            c"SubClass::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            167
        );
        expect_eq!(
            Ptr::to(&mut 0),
            SUB_DATA_ALIVE_COUNT.p(),
            i32,
            i32,
            c"0",
            c"SubData::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            168
        );
        expect_eq_6!(
            Ptr::null(),
            points_back2.back_pointer(),
            SuperClass,
            c"points_back2->BackPointer()",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            169
        );
        points_back2.release();
        self.precise_gc();
        expect_eq!(
            Ptr::to(&mut 0),
            ALIVE_COUNT.p(),
            i32,
            i32,
            c"0",
            c"PointsBack::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            173
        );
        expect_eq!(
            Ptr::to(&mut 0),
            SUPER_CLASS_ALIVE_COUNT.p(),
            i32,
            i32,
            c"0",
            c"SuperClass::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            174
        );
        expect_eq!(
            Ptr::to(&mut 0),
            SUB_CLASS_ALIVE_COUNT.p(),
            i32,
            i32,
            c"0",
            c"SubClass::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            175
        );
        expect_eq!(
            Ptr::to(&mut 0),
            SUB_DATA_ALIVE_COUNT.p(),
            i32,
            i32,
            c"0",
            c"SubData::alive_count_",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            176
        );
        expect_eq_2!(super_class, sub_class, BasicPersistent<SuperClass, StrongPersistentPolicy>, BasicPersistent<SubClass, StrongPersistentPolicy>, c"super_class", c"sub_class", c"../../test/unittests/heap/cppgc/workloads-unittest.cc", 178);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkloadsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Transition".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    121,
                ))
                .0,
            ),
            get_type_id_workloads_test(),
            SuiteApiResolver::<WorkloadsTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc".p(),
                121,
            ),
            SuiteApiResolver::<WorkloadsTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc".p(),
                121,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkloadsTestTransitionTest>(
                    TestFactoryImpl::<WorkloadsTestTransitionTest>::new_workloads_test_transition_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WorkloadsTestTransitionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WorkloadsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WORKLOADS_TEST_TRANSITION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WorkloadsTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: WorkloadsTestTransitionTestVtable {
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
pub struct DynamicallySizedObject {
    pub _empty: u8,
}

impl DynamicallySizedObject {
    #[inline]
    pub unsafe fn create(allocation_handle: Ptr<AllocationHandle>, size: u32) -> Ptr<Self> {
        let _cmp = size as usize > size_of::<Self>();
        rt::check!(_cmp, v8_fatal, c"size > sizeof(DynamicallySizedObject)");
        make_garbage_collected_with_additional_bytes::<Self>(
            allocation_handle,
            AdditionalBytes::new(size.wrapping_sub(size_of::<Self>() as u32)),
        )
    }

    #[inline]
    pub unsafe fn get(&self, i: i32) -> u8 { *self.p().cast::<u8>().offset(i as isize) }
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
    pub unsafe fn get_size(&self, heap: Ptr<RawHeap>) -> usize {
        self.traverse_raw_heap(heap);
        self.accumulated_size
    }

    #[inline]
    pub unsafe fn object_size(header: Ptr<HeapObjectHeader>) -> usize {
        let t = rt::room!(ObjectView<{ AccessMode::NonAtomic as u8 }>);
        t.construct(header);
        t.size()
    }

    #[inline]
    pub unsafe fn visit_heap_object_header(&self, header: Ptr<HeapObjectHeader>) -> bool {
        if header.is_free::<{ AccessMode::NonAtomic as u8 }>() {
            return true;
        }
        let v = Self::object_size(header);
        self.m().accumulated_size = self.accumulated_size.wrapping_add(v);
        true
    }
}

rt::derives!(ObjectSizeCounter as HeapVisitor<ObjectSizeCounter>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkloadsTestBasicFunctionalityTest {
    pub base: WorkloadsTest,
}

rt::derives!(WorkloadsTestBasicFunctionalityTest, base: WorkloadsTest);

impl WorkloadsTestBasicFunctionalityTest {
    pub unsafe fn test_body(&self) {
        const { assert!(ALLOCATION_GRANULARITY % 4 == 0, "Allocation granularity is expected to be a multiple of 4") };
        let heap = Heap::from_mut(self.get_heap());
        let initial_object_payload_size = Ptr::to(&mut ObjectSizeCounter::new()).get_size(heap.raw_heap_mut());
        {
            // When the test starts there may already have been leaked some memory
            // on the heap, so we establish a base line.
            let base_level = initial_object_payload_size;
            let test_pages_allocated = base_level == 0;
            if test_pages_allocated {
                expect_eq_2!(
                    Ptr::to(&mut 0),
                    Ptr::to(&mut heap.stats_collector().allocated_memory_size()),
                    usize,
                    usize,
                    c"0ul",
                    c"heap->stats_collector()->allocated_memory_size()",
                    c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
                    237
                );
            }
            // This allocates objects on the general heap which should add a page of
            // memory.
            let alloc32 = DynamicallySizedObject::create(self.get_allocation_handle(), 32);
            rt::memset_inline(alloc32.cast::<rt::c_void>(), 40i32, 32usize);
            let alloc64 = DynamicallySizedObject::create(self.get_allocation_handle(), 64);
            rt::memset_inline(alloc64.cast::<rt::c_void>(), 27i32, 64usize);
            let mut total: usize = 96;
            expect_eq!(
                Ptr::to(&mut base_level.wrapping_add(total)),
                Ptr::to(&mut Ptr::to(&mut ObjectSizeCounter::new()).get_size(heap.raw_heap_mut())),
                usize,
                usize,
                c"base_level + total",
                c"ObjectSizeCounter().GetSize(heap->raw_heap())",
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
                252
            );
            if test_pages_allocated {
                expect_eq_2!(
                    Ptr::to(&mut (PAGE_SIZE * 2)),
                    Ptr::to(&mut heap.stats_collector().allocated_memory_size()),
                    usize,
                    usize,
                    c"kPageSize * 2",
                    c"heap->stats_collector()->allocated_memory_size()",
                    c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
                    255
                );
            }
            expect_eq!(
                Ptr::to(&mut alloc32.get(0)),
                Ptr::to(&mut 40),
                u8,
                i32,
                c"alloc32->Get(0)",
                c"40",
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
                258
            );
            expect_eq!(
                Ptr::to(&mut alloc32.get(31)),
                Ptr::to(&mut 40),
                u8,
                i32,
                c"alloc32->Get(31)",
                c"40",
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
                259
            );
            expect_eq!(
                Ptr::to(&mut alloc64.get(0)),
                Ptr::to(&mut 27),
                u8,
                i32,
                c"alloc64->Get(0)",
                c"27",
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
                260
            );
            expect_eq!(
                Ptr::to(&mut alloc64.get(63)),
                Ptr::to(&mut 27),
                u8,
                i32,
                c"alloc64->Get(63)",
                c"27",
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
                261
            );
            self.conservative_gc();
            expect_eq!(
                Ptr::to(&mut alloc32.get(0)),
                Ptr::to(&mut 40),
                u8,
                i32,
                c"alloc32->Get(0)",
                c"40",
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
                265
            );
            expect_eq!(
                Ptr::to(&mut alloc32.get(31)),
                Ptr::to(&mut 40),
                u8,
                i32,
                c"alloc32->Get(31)",
                c"40",
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
                266
            );
            expect_eq!(
                Ptr::to(&mut alloc64.get(0)),
                Ptr::to(&mut 27),
                u8,
                i32,
                c"alloc64->Get(0)",
                c"27",
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
                267
            );
            expect_eq_2!(
                Ptr::to(&mut alloc64.get(63)),
                Ptr::to(&mut 27),
                u8,
                i32,
                c"alloc64->Get(63)",
                c"27",
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
                268
            );
        }
        self.precise_gc();
        let mut total: usize = 0;
        let base_level = Ptr::to(&mut ObjectSizeCounter::new()).get_size(heap.raw_heap_mut());
        let test_pages_allocated = base_level == 0;
        if test_pages_allocated {
            expect_eq_2!(
                Ptr::to(&mut 0),
                Ptr::to(&mut heap.stats_collector().allocated_memory_size()),
                usize,
                usize,
                c"0ul",
                c"heap->stats_collector()->allocated_memory_size()",
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
                276
            );
        }
        let big: u32 = 1008;
        rt::object!(
            big_area =
                BasicPersistent::<DynamicallySizedObject, StrongPersistentPolicy>::construct_dynamically_sized_object(
                    DynamicallySizedObject::create(self.get_allocation_handle(), big),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_103_VALUE.p() })
                )
        );
        total = total.wrapping_add(big as usize);
        let mut persistent_count: usize = 0;
        rt::local!(persistents, [Ptr<BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>>; 100000]);
        for i in 0..1000i32 {
            let size = (128 + i * 8) as u32;
            total = total.wrapping_add(size as usize);
            let p = rt::operator_new(size_of::<BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>>())
                .cast::<BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>>();
            p.construct_dynamically_sized_object(
                DynamicallySizedObject::create(self.get_allocation_handle(), size),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_390_VALUE.p() }),
            );
            let v = persistent_count;
            persistent_count = v.wrapping_add(1);
            *persistents.cast::<Ptr<BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>>>().add(v).m() = p;
            // The allocations in the loop may trigger GC with lazy sweeping.
            heap.sweeper_mut().finish_if_running();
            expect_eq!(
                Ptr::to(&mut base_level.wrapping_add(total)),
                Ptr::to(&mut Ptr::to(&mut ObjectSizeCounter::new()).get_size(heap.raw_heap_mut())),
                usize,
                usize,
                c"base_level + total",
                c"ObjectSizeCounter().GetSize(heap->raw_heap())",
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
                296
            );
            if test_pages_allocated {
                expect_eq_2!(
                    Ptr::to(&mut 0),
                    Ptr::to(&mut (heap.stats_collector().allocated_memory_size() & (PAGE_SIZE - 1))),
                    usize,
                    usize,
                    c"0ul",
                    c"heap->stats_collector()->allocated_memory_size() & (kPageSize - 1)",
                    c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
                    299
                );
            }
        }
        let alloc32b = DynamicallySizedObject::create(self.get_allocation_handle(), 32);
        rt::memset_inline(alloc32b.cast::<rt::c_void>(), 40i32, 32usize);
        let alloc64b = DynamicallySizedObject::create(self.get_allocation_handle(), 64);
        rt::memset_inline(alloc64b.cast::<rt::c_void>(), 27i32, 64usize);
        expect_true!(
            alloc32b != alloc64b,
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            c"alloc32b != alloc64b",
            310
        );
        total = total.wrapping_add(96);
        expect_eq!(
            Ptr::to(&mut base_level.wrapping_add(total)),
            Ptr::to(&mut Ptr::to(&mut ObjectSizeCounter::new()).get_size(heap.raw_heap_mut())),
            usize,
            usize,
            c"base_level + total",
            c"ObjectSizeCounter().GetSize(heap->raw_heap())",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            314
        );
        if test_pages_allocated {
            expect_eq_2!(
                Ptr::to(&mut 0),
                Ptr::to(&mut (heap.stats_collector().allocated_memory_size() & (PAGE_SIZE - 1))),
                usize,
                usize,
                c"0ul",
                c"heap->stats_collector()->allocated_memory_size() & (kPageSize - 1)",
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
                317
            );
        }
        self.precise_gc();
        total = total.wrapping_sub(96);
        if test_pages_allocated {
            expect_eq_2!(
                Ptr::to(&mut 0),
                Ptr::to(&mut (heap.stats_collector().allocated_memory_size() & (PAGE_SIZE - 1))),
                usize,
                usize,
                c"0ul",
                c"heap->stats_collector()->allocated_memory_size() & (kPageSize - 1)",
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
                325
            );
        }
        // Clear the persistent, so that the big area will be garbage collected.
        big_area.release();
        self.precise_gc();
        total = total.wrapping_sub(big as usize);
        expect_eq!(
            Ptr::to(&mut base_level.wrapping_add(total)),
            Ptr::to(&mut Ptr::to(&mut ObjectSizeCounter::new()).get_size(heap.raw_heap_mut())),
            usize,
            usize,
            c"base_level + total",
            c"ObjectSizeCounter().GetSize(heap->raw_heap())",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            333
        );
        if test_pages_allocated {
            expect_eq_2!(
                Ptr::to(&mut 0),
                Ptr::to(&mut (heap.stats_collector().allocated_memory_size() & (PAGE_SIZE - 1))),
                usize,
                usize,
                c"0ul",
                c"heap->stats_collector()->allocated_memory_size() & (kPageSize - 1)",
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
                336
            );
        }
        expect_eq!(
            Ptr::to(&mut base_level.wrapping_add(total)),
            Ptr::to(&mut Ptr::to(&mut ObjectSizeCounter::new()).get_size(heap.raw_heap_mut())),
            usize,
            usize,
            c"base_level + total",
            c"ObjectSizeCounter().GetSize(heap->raw_heap())",
            c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
            339
        );
        if test_pages_allocated {
            expect_eq_2!(
                Ptr::to(&mut 0),
                Ptr::to(&mut (heap.stats_collector().allocated_memory_size() & (PAGE_SIZE - 1))),
                usize,
                usize,
                c"0ul",
                c"heap->stats_collector()->allocated_memory_size() & (kPageSize - 1)",
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc",
                342
            );
        }
        for i in 0..persistent_count {
            let p = *persistents.cast::<Ptr<BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>>>().add(i);
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
            *persistents.cast::<Ptr<BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>>>().add(i).m() =
                Ptr::null();
        }
    }
}

pub static WORKLOADS_TEST_BASIC_FUNCTIONALITY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_workloads_test_basic_functionality_test_test_info() {
    *WORKLOADS_TEST_BASIC_FUNCTIONALITY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkloadsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BasicFunctionality".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/workloads-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    225,
                ))
                .0,
            ),
            get_type_id_workloads_test(),
            SuiteApiResolver::<WorkloadsTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc".p(),
                225,
            ),
            SuiteApiResolver::<WorkloadsTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/workloads-unittest.cc".p(),
                225,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkloadsTestBasicFunctionalityTest>(
                    TestFactoryImpl::<WorkloadsTestBasicFunctionalityTest>::new_workloads_test_basic_functionality_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WorkloadsTestBasicFunctionalityTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WorkloadsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WORKLOADS_TEST_BASIC_FUNCTIONALITY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WorkloadsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WorkloadsTestBasicFunctionalityTestVtable {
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
