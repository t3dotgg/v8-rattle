// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/collection-barrier-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrCollectionBarrierTestClearTest, UniquePtrCollectionBarrierTestGetTest,
    UniquePtrCollectionBarrierTestSetLastResortTest, UniquePtrCollectionBarrierTestSetMajorTest, allocator,
    make_unique,
};
use crate::lib::optional::{NULLOPT_STATIC, nullopt_t, optional_2};
use crate::lib::string::string;
use crate::src::common::globals::{RequestedGCKind, requested_gc_kind};
use crate::src::heap::collection_barrier::CollectionRequest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_false, expect_false_2,
    expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionBarrierTestSetMajorTest {
    pub base: Test,
}

rt::derives!(CollectionBarrierTestSetMajorTest, base: Test);

impl CollectionBarrierTestSetMajorTest {
    pub unsafe fn test_body(&self) {
        let request = CollectionRequest::new();
        expect_false!(
            request.set(requested_gc_kind::MAJOR),
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            c"request.Set(RequestedGCKind::kMajor)",
            16
        );
        expect_true!(
            request.has(requested_gc_kind::MAJOR),
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            c"request.Has(RequestedGCKind::kMajor)",
            17
        );
        expect_true!(
            request.set(requested_gc_kind::MAJOR),
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            c"request.Set(RequestedGCKind::kMajor)",
            18
        );
        expect_false_2!(
            request.set(requested_gc_kind::LAST_RESORT),
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            c"request.Set(RequestedGCKind::kLastResort)",
            20
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CollectionBarrierTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SetMajor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/collection-barrier-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    14,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/collection-barrier-unittest.cc".p(),
                14,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/collection-barrier-unittest.cc".p(),
                14,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCollectionBarrierTestSetMajorTest>(
                    TestFactoryImpl::<CollectionBarrierTestSetMajorTest>::new_collection_barrier_test_set_major_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CollectionBarrierTestSetMajorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(COLLECTION_BARRIER_TEST_SET_MAJOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionBarrierTestSetMajorTestVtable {
    pub destroy: unsafe fn(*mut CollectionBarrierTestSetMajorTest),
    pub delete: unsafe fn(*mut CollectionBarrierTestSetMajorTest),
    pub set_up: unsafe fn(*mut CollectionBarrierTestSetMajorTest),
    pub tear_down: unsafe fn(*mut CollectionBarrierTestSetMajorTest),
    pub test_body: unsafe fn(*mut CollectionBarrierTestSetMajorTest),
    pub setup: unsafe fn(*mut CollectionBarrierTestSetMajorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COLLECTION_BARRIER_TEST_SET_MAJOR_TEST_VTABLE: rt::Const<(
    rt::VTable<CollectionBarrierTestSetMajorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CollectionBarrierTestSetMajorTestVtable {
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
pub struct CollectionBarrierTestSetLastResortTest {
    pub base: Test,
}

rt::derives!(CollectionBarrierTestSetLastResortTest, base: Test);

impl CollectionBarrierTestSetLastResortTest {
    pub unsafe fn test_body(&self) {
        let request = CollectionRequest::new();
        expect_false!(
            request.set(requested_gc_kind::LAST_RESORT),
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            c"request.Set(RequestedGCKind::kLastResort)",
            25
        );
        expect_true!(
            request.has(requested_gc_kind::LAST_RESORT),
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            c"request.Has(RequestedGCKind::kLastResort)",
            26
        );
        expect_false!(
            request.has(requested_gc_kind::MAJOR),
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            c"request.Has(RequestedGCKind::kMajor)",
            27
        );
        expect_true!(
            request.set(requested_gc_kind::LAST_RESORT),
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            c"request.Set(RequestedGCKind::kLastResort)",
            28
        );
        expect_true_2!(
            request.set(requested_gc_kind::MAJOR),
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            c"request.Set(RequestedGCKind::kMajor)",
            30
        );
    }
}

pub static COLLECTION_BARRIER_TEST_SET_LAST_RESORT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_collection_barrier_test_set_last_resort_test_test_info() {
    *COLLECTION_BARRIER_TEST_SET_LAST_RESORT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CollectionBarrierTest".p(), rt::zeroed!(allocator<i8>))).0), c"SetLastResort".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/collection-barrier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 23)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/collection-barrier-unittest.cc".p(), 23), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/collection-barrier-unittest.cc".p(), 23), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCollectionBarrierTestSetLastResortTest>(TestFactoryImpl::<CollectionBarrierTestSetLastResortTest>::new_collection_barrier_test_set_last_resort_test())).0).release().cast())
    };
}

impl CollectionBarrierTestSetLastResortTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(COLLECTION_BARRIER_TEST_SET_LAST_RESORT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionBarrierTestSetLastResortTestVtable {
    pub destroy: unsafe fn(*mut CollectionBarrierTestSetLastResortTest),
    pub delete: unsafe fn(*mut CollectionBarrierTestSetLastResortTest),
    pub set_up: unsafe fn(*mut CollectionBarrierTestSetLastResortTest),
    pub tear_down: unsafe fn(*mut CollectionBarrierTestSetLastResortTest),
    pub test_body: unsafe fn(*mut CollectionBarrierTestSetLastResortTest),
    pub setup: unsafe fn(*mut CollectionBarrierTestSetLastResortTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COLLECTION_BARRIER_TEST_SET_LAST_RESORT_TEST_VTABLE: rt::Const<(
    rt::VTable<CollectionBarrierTestSetLastResortTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CollectionBarrierTestSetLastResortTestVtable {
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
pub struct CollectionBarrierTestGetTest {
    pub base: Test,
}

rt::derives!(CollectionBarrierTestGetTest, base: Test);

impl CollectionBarrierTestGetTest {
    pub unsafe fn test_body(&self) {
        let request = CollectionRequest::new();
        expect_eq!(
            Ptr::to(&mut request.get()),
            NULLOPT_STATIC.p(),
            optional_2<u8>,
            nullopt_t,
            c"request.Get()",
            c"std::nullopt",
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            35
        );
        expect_false!(
            request.set(requested_gc_kind::MAJOR),
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            c"request.Set(RequestedGCKind::kMajor)",
            37
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional_2::<RequestedGCKind>(c"request.Get()".p(), c"RequestedGCKind::kMajor".p(), Ptr::to(&mut request.get()), Ptr::to(&mut requested_gc_kind::MAJOR)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/collection-barrier-unittest.cc".p(),
                        38,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_false!(
            request.set(requested_gc_kind::LAST_RESORT),
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            c"request.Set(RequestedGCKind::kLastResort)",
            40
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional_2::<RequestedGCKind>(c"request.Get()".p(), c"RequestedGCKind::kLastResort".p(), Ptr::to(&mut request.get()), Ptr::to(&mut requested_gc_kind::LAST_RESORT)));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/collection-barrier-unittest.cc".p(),
                    41,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static COLLECTION_BARRIER_TEST_GET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_collection_barrier_test_get_test_test_info() {
    *COLLECTION_BARRIER_TEST_GET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CollectionBarrierTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Get".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/collection-barrier-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    33,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/collection-barrier-unittest.cc".p(),
                33,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/collection-barrier-unittest.cc".p(),
                33,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCollectionBarrierTestGetTest>(
                    TestFactoryImpl::<CollectionBarrierTestGetTest>::new_collection_barrier_test_get_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CollectionBarrierTestGetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(COLLECTION_BARRIER_TEST_GET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionBarrierTestGetTestVtable {
    pub destroy: unsafe fn(*mut CollectionBarrierTestGetTest),
    pub delete: unsafe fn(*mut CollectionBarrierTestGetTest),
    pub set_up: unsafe fn(*mut CollectionBarrierTestGetTest),
    pub tear_down: unsafe fn(*mut CollectionBarrierTestGetTest),
    pub test_body: unsafe fn(*mut CollectionBarrierTestGetTest),
    pub setup: unsafe fn(*mut CollectionBarrierTestGetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COLLECTION_BARRIER_TEST_GET_TEST_VTABLE: rt::Const<(rt::VTable<CollectionBarrierTestGetTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CollectionBarrierTestGetTestVtable {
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
pub struct CollectionBarrierTestClearTest {
    pub base: Test,
}

rt::derives!(CollectionBarrierTestClearTest, base: Test);

impl CollectionBarrierTestClearTest {
    pub unsafe fn test_body(&self) {
        let request = CollectionRequest::new();
        expect_false!(
            request.set(requested_gc_kind::MAJOR),
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            c"request.Set(RequestedGCKind::kMajor)",
            46
        );
        expect_true!(
            request.clear(requested_gc_kind::MAJOR),
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            c"request.Clear(RequestedGCKind::kMajor)",
            47
        );
        expect_false!(
            request.has_any(),
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            c"request.HasAny()",
            48
        );
        expect_false!(
            request.set(requested_gc_kind::MAJOR),
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            c"request.Set(RequestedGCKind::kMajor)",
            50
        );
        expect_false!(
            request.set(requested_gc_kind::LAST_RESORT),
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            c"request.Set(RequestedGCKind::kLastResort)",
            51
        );
        expect_true!(
            request.clear(requested_gc_kind::LAST_RESORT),
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            c"request.Clear(RequestedGCKind::kLastResort)",
            52
        );
        expect_false!(
            request.has_any(),
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            c"request.HasAny()",
            53
        );
        expect_false!(
            request.set(requested_gc_kind::MAJOR),
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            c"request.Set(RequestedGCKind::kMajor)",
            55
        );
        expect_false!(
            request.clear(requested_gc_kind::LAST_RESORT),
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            c"request.Clear(RequestedGCKind::kLastResort)",
            56
        );
        expect_false_2!(
            request.has_any(),
            c"../../test/unittests/heap/collection-barrier-unittest.cc",
            c"request.HasAny()",
            57
        );
    }
}

pub static COLLECTION_BARRIER_TEST_CLEAR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_collection_barrier_test_clear_test_test_info() {
    *COLLECTION_BARRIER_TEST_CLEAR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CollectionBarrierTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Clear".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/collection-barrier-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    44,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/collection-barrier-unittest.cc".p(),
                44,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/collection-barrier-unittest.cc".p(),
                44,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCollectionBarrierTestClearTest>(
                    TestFactoryImpl::<CollectionBarrierTestClearTest>::new_collection_barrier_test_clear_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CollectionBarrierTestClearTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(COLLECTION_BARRIER_TEST_CLEAR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionBarrierTestClearTestVtable {
    pub destroy: unsafe fn(*mut CollectionBarrierTestClearTest),
    pub delete: unsafe fn(*mut CollectionBarrierTestClearTest),
    pub set_up: unsafe fn(*mut CollectionBarrierTestClearTest),
    pub tear_down: unsafe fn(*mut CollectionBarrierTestClearTest),
    pub test_body: unsafe fn(*mut CollectionBarrierTestClearTest),
    pub setup: unsafe fn(*mut CollectionBarrierTestClearTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COLLECTION_BARRIER_TEST_CLEAR_TEST_VTABLE: rt::Const<(rt::VTable<CollectionBarrierTestClearTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CollectionBarrierTestClearTestVtable {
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
