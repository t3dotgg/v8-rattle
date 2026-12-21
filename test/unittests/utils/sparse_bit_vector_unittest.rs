// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/utils/sparse-bit-vector-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrSparseBitVectorTestConstructionAndIterationTest, UniquePtrSparseBitVectorTestContainsTest,
    UniquePtrSparseBitVectorTestRemoveTest, UniquePtrSparseBitVectorTestReuseEmptySegmentsTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::tuple::tuple_1_2;
use crate::lib::vector::vector;
use crate::src::common::globals::MAX_INT;
use crate::src::copies::lib::tuple::TupleI32I32;
use crate::src::utils::sparse_bit_vector::SparseBitVector;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    elements_are_i32, elements_are_i32_i32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_sparse_bit_vector_test;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    elements_are_with_2_matchers, elements_are_with_6_matchers, elements_are_with_matcher, expect_that_6,
    make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_false, expect_gt, expect_gt_2,
    expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorBuilder {
    pub vector: SparseBitVector,
}

impl SparseBitVectorBuilder {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self { Self { vector: SparseBitVector::new(zone) } }

    #[inline]
    pub unsafe fn add_with_7_values(
        &self,
        values: i32,
        values_2: i32,
        values_3: i32,
        values_4: i32,
        values_5: i32,
        values_6: i32,
        values_7: i32,
    ) -> Ptr<Self> {
        self.vector.add(values);
        self.vector.add(values_2);
        self.vector.add(values_3);
        self.vector.add(values_4);
        self.vector.add(values_5);
        self.vector.add(values_6);
        self.vector.add(values_7);
        self.p()
    }

    #[inline]
    pub unsafe fn add_with_6_values(
        &self,
        values: i32,
        values_2: i32,
        values_3: i32,
        values_4: i32,
        values_5: i32,
        values_6: i32,
    ) -> Ptr<Self> {
        self.vector.add(values);
        self.vector.add(values_2);
        self.vector.add(values_3);
        self.vector.add(values_4);
        self.vector.add(values_5);
        self.vector.add(values_6);
        self.p()
    }

    #[inline]
    pub unsafe fn add_with_4_values(&self, values: i32, values_2: i32, values_3: i32, values_4: i32) -> Ptr<Self> {
        self.vector.add(values);
        self.vector.add(values_2);
        self.vector.add(values_3);
        self.vector.add(values_4);
        self.p()
    }

    #[inline]
    pub unsafe fn add_with_3_values(&self, values: i32, values_2: i32, values_3: i32) -> Ptr<Self> {
        self.vector.add(values);
        self.vector.add(values_2);
        self.vector.add(values_3);
        self.p()
    }

    #[inline]
    pub unsafe fn remove(&self, values: i32) -> Ptr<Self> {
        self.vector.remove(values);
        self.p()
    }

    #[inline]
    pub unsafe fn to_std_vector(&self, ret: Ptr<vector<i32, allocator<i32>>>) {
        *ret.m() = vector::with_first_first_2(self.vector.begin(), self.vector.end());
    }

    #[inline]
    pub unsafe fn get(&self) -> SparseBitVector { self.vector }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTest {
    pub base: TestWithZone,
}

rt::derives!(SparseBitVectorTest, base: TestWithZone);

impl SparseBitVectorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SPARSE_BIT_VECTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }

    #[inline]
    pub unsafe fn b(&self) -> SparseBitVectorBuilder { SparseBitVectorBuilder::new(self.zone()) }

    #[inline]
    pub unsafe fn make_i32(&self, values: i32, values_2: i32, values_3: i32, values_4: i32) -> SparseBitVector {
        (*Ptr::to(&mut self.b())).add_with_4_values(values, values_2, values_3, values_4).get()
    }

    #[inline]
    pub unsafe fn make(&self, values: i32, values_2: i32, values_3: i32) -> SparseBitVector {
        (*Ptr::to(&mut self.b())).add_with_3_values(values, values_2, values_3).get()
    }

    #[inline]
    pub unsafe fn vector_of_with_7_values(
        &self,
        ret: Ptr<vector<i32, allocator<i32>>>,
        values: i32,
        values_2: i32,
        values_3: i32,
        values_4: i32,
        values_5: i32,
        values_6: i32,
        values_7: i32,
    ) {
        (*Ptr::to(&mut self.b()))
            .add_with_7_values(values, values_2, values_3, values_4, values_5, values_6, values_7)
            .to_std_vector(ret);
    }

    #[inline]
    pub unsafe fn vector_of_with_6_values(
        &self,
        ret: Ptr<vector<i32, allocator<i32>>>,
        values: i32,
        values_2: i32,
        values_3: i32,
        values_4: i32,
        values_5: i32,
        values_6: i32,
    ) {
        (*Ptr::to(&mut self.b()))
            .add_with_6_values(values, values_2, values_3, values_4, values_5, values_6)
            .to_std_vector(ret);
    }

    #[inline]
    pub unsafe fn vector_of_with_4_values(
        &self,
        ret: Ptr<vector<i32, allocator<i32>>>,
        values: i32,
        values_2: i32,
        values_3: i32,
        values_4: i32,
    ) {
        (*Ptr::to(&mut self.b())).add_with_4_values(values, values_2, values_3, values_4).to_std_vector(ret);
    }

    #[inline]
    pub unsafe fn vector_of_with_3_values(
        &self,
        ret: Ptr<vector<i32, allocator<i32>>>,
        values: i32,
        values_2: i32,
        values_3: i32,
    ) {
        (*Ptr::to(&mut self.b())).add_with_3_values(values, values_2, values_3).to_std_vector(ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTestVtable {
    pub destroy: unsafe fn(*mut SparseBitVectorTest),
    pub delete: unsafe fn(*mut SparseBitVectorTest),
    pub set_up: unsafe fn(*mut SparseBitVectorTest),
    pub tear_down: unsafe fn(*mut SparseBitVectorTest),
    pub test_body: unsafe fn(*mut SparseBitVectorTest),
    pub setup: unsafe fn(*mut SparseBitVectorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPARSE_BIT_VECTOR_TEST_VTABLE: rt::Const<(rt::VTable<SparseBitVectorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SparseBitVectorTestVtable {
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
pub struct SparseBitVectorTestConstructionAndIterationTest {
    pub base: SparseBitVectorTest,
}

rt::derives!(SparseBitVectorTestConstructionAndIterationTest, base: SparseBitVectorTest);

impl SparseBitVectorTestConstructionAndIterationTest {
    pub unsafe fn test_body(&self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let a = make_predicate_formatter_from_matcher(elements_are_i32(0, 2, 4));
                rt::temp!(t, vector<i32, allocator<i32>>);
                self.vector_of_with_3_values(t.p(), 0, 2, 4);
                a.call_2::<vector<i32, allocator<i32>>, Matcher<Ptr<i32>, i32>, i32, 3>(
                    gtest_ar.p(),
                    c"VectorOf(0, 2, 4)".p(),
                    t.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(),
                        63,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let a = make_predicate_formatter_from_matcher(elements_are_i32_i32(2000, 6000, 8000, 10000));
                rt::temp!(t, vector<i32, allocator<i32>>);
                self.vector_of_with_4_values(t.p(), 2000, 8000, 6000, 10000);
                a.call_2::<vector<i32, allocator<i32>>, i32, (), 0>(
                    gtest_ar.p(),
                    c"VectorOf(2000, 8000, 6000, 10000)".p(),
                    t.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(),
                        65,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let a = make_predicate_formatter_from_matcher(elements_are_i32(0, 2, 4));
                rt::temp!(t, vector<i32, allocator<i32>>);
                self.vector_of_with_7_values(t.p(), 0, 2, 2, 0, 4, 2, 4);
                a.call_2::<vector<i32, allocator<i32>>, Matcher<Ptr<i32>, i32>, i32, 3>(
                    gtest_ar.p(),
                    c"VectorOf(0, 2, 2, 0, 4, 2, 4)".p(),
                    t.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(),
                        66,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let a =
                    make_predicate_formatter_from_matcher(elements_are_with_6_matchers::<i32>(7, 15, 31, 63, 127, 255));
                rt::temp!(t, vector<i32, allocator<i32>>);
                self.vector_of_with_6_values(t.p(), 7, 15, 31, 63, 127, 255);
                a.call_2::<vector<i32, allocator<i32>>, i32, (), 0>(
                    gtest_ar.p(),
                    c"VectorOf(7, 15, 31, 63, 127, 255)".p(),
                    t.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(),
                        68,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            let a = make_predicate_formatter_from_matcher(elements_are_with_6_matchers::<i32>(7, 15, 31, 63, 127, 255));
            rt::temp!(t, vector<i32, allocator<i32>>);
            self.vector_of_with_6_values(t.p(), 255, 127, 63, 31, 15, 7);
            a.call_2::<vector<i32, allocator<i32>>, i32, (), 0>(
                gtest_ar.p(),
                c"VectorOf(255, 127, 63, 31, 15, 7)".p(),
                t.live(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(),
                    70,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SparseBitVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConstructionAndIteration".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_type_id_sparse_bit_vector_test(), SuiteApiResolver::<SparseBitVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(), 62), SuiteApiResolver::<SparseBitVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSparseBitVectorTestConstructionAndIterationTest>(TestFactoryImpl::<SparseBitVectorTestConstructionAndIterationTest>::new_sparse_bit_vector_test_construction_and_iteration_test())).0).release().cast())
    };
}

impl SparseBitVectorTestConstructionAndIterationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SparseBitVectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SPARSE_BIT_VECTOR_TEST_CONSTRUCTION_AND_ITERATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SparseBitVectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTestConstructionAndIterationTestVtable {
    pub destroy: unsafe fn(*mut SparseBitVectorTestConstructionAndIterationTest),
    pub delete: unsafe fn(*mut SparseBitVectorTestConstructionAndIterationTest),
    pub set_up: unsafe fn(*mut SparseBitVectorTestConstructionAndIterationTest),
    pub tear_down: unsafe fn(*mut SparseBitVectorTestConstructionAndIterationTest),
    pub test_body: unsafe fn(*mut SparseBitVectorTestConstructionAndIterationTest),
    pub setup: unsafe fn(*mut SparseBitVectorTestConstructionAndIterationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPARSE_BIT_VECTOR_TEST_CONSTRUCTION_AND_ITERATION_TEST_VTABLE: rt::Const<(
    rt::VTable<SparseBitVectorTestConstructionAndIterationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SparseBitVectorTestConstructionAndIterationTestVtable {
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
pub struct SparseBitVectorTestContainsTest {
    pub base: SparseBitVectorTest,
}

rt::derives!(SparseBitVectorTestContainsTest, base: SparseBitVectorTest);

impl SparseBitVectorTestContainsTest {
    pub unsafe fn test_body(&self) {
        expect_true!(
            self.make(0, 2, 4).contains(0),
            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc",
            c"Make(0, 2, 4).Contains(0)",
            74
        );
        expect_false!(
            self.make(0, 2, 4).contains(1),
            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc",
            c"Make(0, 2, 4).Contains(1)",
            75
        );
        expect_true!(
            self.make(0, 2, 4).contains(2),
            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc",
            c"Make(0, 2, 4).Contains(2)",
            76
        );
        expect_false!(
            self.make(0, 2, 4).contains(3),
            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc",
            c"Make(0, 2, 4).Contains(3)",
            77
        );
        expect_true!(
            self.make(0, 2, 4).contains(4),
            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc",
            c"Make(0, 2, 4).Contains(4)",
            78
        );
        expect_true_2!(
            self.make_i32(2000, 8000, 6000, 10000).contains(6000),
            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc",
            c"Make(2000, 8000, 6000, 10000).Contains(6000)",
            79
        );
    }
}

pub static SPARSE_BIT_VECTOR_TEST_CONTAINS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sparse_bit_vector_test_contains_test_test_info() {
    *SPARSE_BIT_VECTOR_TEST_CONTAINS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SparseBitVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Contains".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    73,
                ))
                .0,
            ),
            get_type_id_sparse_bit_vector_test(),
            SuiteApiResolver::<SparseBitVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(),
                73,
            ),
            SuiteApiResolver::<SparseBitVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(),
                73,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSparseBitVectorTestContainsTest>(
                    TestFactoryImpl::<SparseBitVectorTestContainsTest>::new_sparse_bit_vector_test_contains_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SparseBitVectorTestContainsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SparseBitVectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SPARSE_BIT_VECTOR_TEST_CONTAINS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SparseBitVectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTestContainsTestVtable {
    pub destroy: unsafe fn(*mut SparseBitVectorTestContainsTest),
    pub delete: unsafe fn(*mut SparseBitVectorTestContainsTest),
    pub set_up: unsafe fn(*mut SparseBitVectorTestContainsTest),
    pub tear_down: unsafe fn(*mut SparseBitVectorTestContainsTest),
    pub test_body: unsafe fn(*mut SparseBitVectorTestContainsTest),
    pub setup: unsafe fn(*mut SparseBitVectorTestContainsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPARSE_BIT_VECTOR_TEST_CONTAINS_TEST_VTABLE: rt::Const<
    (rt::VTable<SparseBitVectorTestContainsTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SparseBitVectorTestContainsTestVtable {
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
pub struct SparseBitVectorTestRemoveTest {
    pub base: SparseBitVectorTest,
}

rt::derives!(SparseBitVectorTestRemoveTest, base: SparseBitVectorTest);

impl SparseBitVectorTestRemoveTest {
    pub unsafe fn test_body(&self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(SparseBitVectorBuilder);
                let a = make_predicate_formatter_from_matcher(elements_are_with_2_matchers::<_, TupleI32I32>(2, 4));
                t = self.b();
                rt::temp!(t_2, vector<i32, allocator<i32>>);
                t.add_with_3_values(0, 2, 4).remove(0).to_std_vector(t_2.p());
                a.call_2::<vector<i32, allocator<i32>>, Matcher<Ptr<i32>, i32>, i32, 0>(
                    gtest_ar.p(),
                    c"B().Add(0, 2, 4).Remove(0).ToStdVector()".p(),
                    t_2.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(),
                        83,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(SparseBitVectorBuilder);
                let a = make_predicate_formatter_from_matcher(elements_are_i32(0, 2, 4));
                t = self.b();
                rt::temp!(t_2, vector<i32, allocator<i32>>);
                t.add_with_3_values(0, 2, 4).remove(1).to_std_vector(t_2.p());
                a.call_2::<vector<i32, allocator<i32>>, Matcher<Ptr<i32>, i32>, i32, 3>(
                    gtest_ar.p(),
                    c"B().Add(0, 2, 4).Remove(1).ToStdVector()".p(),
                    t_2.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(),
                        84,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(SparseBitVectorBuilder);
                let a = make_predicate_formatter_from_matcher(elements_are_with_2_matchers::<_, TupleI32I32>(0, 4));
                t = self.b();
                rt::temp!(t_2, vector<i32, allocator<i32>>);
                t.add_with_3_values(0, 2, 4).remove(2).to_std_vector(t_2.p());
                a.call_2::<vector<i32, allocator<i32>>, Matcher<Ptr<i32>, i32>, i32, 0>(
                    gtest_ar.p(),
                    c"B().Add(0, 2, 4).Remove(2).ToStdVector()".p(),
                    t_2.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(),
                        85,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(SparseBitVectorBuilder);
                let a = make_predicate_formatter_from_matcher(elements_are_i32(0, 2, 4));
                t = self.b();
                rt::temp!(t_2, vector<i32, allocator<i32>>);
                t.add_with_3_values(0, 2, 4).remove(3).to_std_vector(t_2.p());
                a.call_2::<vector<i32, allocator<i32>>, Matcher<Ptr<i32>, i32>, i32, 3>(
                    gtest_ar.p(),
                    c"B().Add(0, 2, 4).Remove(3).ToStdVector()".p(),
                    t_2.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(),
                        86,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(SparseBitVectorBuilder);
                let a = make_predicate_formatter_from_matcher(elements_are_with_2_matchers::<_, TupleI32I32>(0, 2));
                t = self.b();
                rt::temp!(t_2, vector<i32, allocator<i32>>);
                t.add_with_3_values(0, 2, 4).remove(4).to_std_vector(t_2.p());
                a.call_2::<vector<i32, allocator<i32>>, Matcher<Ptr<i32>, i32>, i32, 0>(
                    gtest_ar.p(),
                    c"B().Add(0, 2, 4).Remove(4).ToStdVector()".p(),
                    t_2.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(),
                        87,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(SparseBitVectorBuilder);
                let a = make_predicate_formatter_from_matcher(elements_are_i32(2000, 6000, 8000));
                t = self.b();
                rt::temp!(t_2, vector<i32, allocator<i32>>);
                t.add_with_3_values(2000, 8000, 6000).remove(MAX_INT).to_std_vector(t_2.p());
                a.call_2::<vector<i32, allocator<i32>>, Matcher<Ptr<i32>, i32>, i32, 3>(
                    gtest_ar.p(),
                    c"B().Add(2000, 8000, 6000).Remove(kMaxInt).ToStdVector()".p(),
                    t_2.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(),
                        89,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(SparseBitVectorBuilder);
                let a =
                    make_predicate_formatter_from_matcher(elements_are_with_2_matchers::<_, TupleI32I32>(2000, 6000));
                t = self.b();
                rt::temp!(t_2, vector<i32, allocator<i32>>);
                t.add_with_3_values(2000, 8000, 6000).remove(8000).to_std_vector(t_2.p());
                a.call_2::<vector<i32, allocator<i32>>, Matcher<Ptr<i32>, i32>, i32, 0>(
                    gtest_ar.p(),
                    c"B().Add(2000, 8000, 6000).Remove(8000).ToStdVector()".p(),
                    t_2.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(),
                        91,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            let mut t = rt::room!(SparseBitVectorBuilder);
            let a = make_predicate_formatter_from_matcher(elements_are_with_2_matchers::<_, TupleI32I32>(6000, 8000));
            t = self.b();
            rt::temp!(t_2, vector<i32, allocator<i32>>);
            t.add_with_3_values(2000, 8000, 6000).remove(2000).to_std_vector(t_2.p());
            a.call_2::<vector<i32, allocator<i32>>, Matcher<Ptr<i32>, i32>, i32, 0>(
                gtest_ar.p(),
                c"B().Add(2000, 8000, 6000).Remove(2000).ToStdVector()".p(),
                t_2.live(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(),
                    93,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SPARSE_BIT_VECTOR_TEST_REMOVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sparse_bit_vector_test_remove_test_test_info() {
    *SPARSE_BIT_VECTOR_TEST_REMOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SparseBitVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Remove".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    82,
                ))
                .0,
            ),
            get_type_id_sparse_bit_vector_test(),
            SuiteApiResolver::<SparseBitVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(),
                82,
            ),
            SuiteApiResolver::<SparseBitVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(),
                82,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSparseBitVectorTestRemoveTest>(
                    TestFactoryImpl::<SparseBitVectorTestRemoveTest>::new_sparse_bit_vector_test_remove_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SparseBitVectorTestRemoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SparseBitVectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SPARSE_BIT_VECTOR_TEST_REMOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SparseBitVectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTestRemoveTestVtable {
    pub destroy: unsafe fn(*mut SparseBitVectorTestRemoveTest),
    pub delete: unsafe fn(*mut SparseBitVectorTestRemoveTest),
    pub set_up: unsafe fn(*mut SparseBitVectorTestRemoveTest),
    pub tear_down: unsafe fn(*mut SparseBitVectorTestRemoveTest),
    pub test_body: unsafe fn(*mut SparseBitVectorTestRemoveTest),
    pub setup: unsafe fn(*mut SparseBitVectorTestRemoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPARSE_BIT_VECTOR_TEST_REMOVE_TEST_VTABLE: rt::Const<(rt::VTable<SparseBitVectorTestRemoveTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SparseBitVectorTestRemoveTestVtable {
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
pub struct SparseBitVectorTestReuseEmptySegmentsTest {
    pub base: SparseBitVectorTest,
}

rt::derives!(SparseBitVectorTestReuseEmptySegmentsTest, base: SparseBitVectorTest);

impl SparseBitVectorTestReuseEmptySegmentsTest {
    pub unsafe fn test_body(&self) {
        let vec = SparseBitVector::new(self.zone());
        vec.add(1000);
        let allocated_with_one_segment = self.zone().allocation_size();
        expect_gt!(
            allocated_with_one_segment.p(),
            Ptr::to(&mut 0),
            c"allocated_with_one_segment",
            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc",
            100
        );
        // Removing bit 1000 leaves an empty segment that should be reused for the
        // next out-of-range bits (both higher and lower).
        vec.remove(1000);
        vec.add(2000);
        expect_eq!(
            allocated_with_one_segment.p(),
            Ptr::to(&mut self.zone().allocation_size()),
            usize,
            usize,
            c"allocated_with_one_segment",
            c"zone()->allocation_size()",
            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc",
            106
        );
        vec.remove(2000);
        vec.add(500);
        expect_eq!(
            allocated_with_one_segment.p(),
            Ptr::to(&mut self.zone().allocation_size()),
            usize,
            usize,
            c"allocated_with_one_segment",
            c"zone()->allocation_size()",
            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc",
            109
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1_2>(500)).call_2::<vector<i32, allocator<i32>>, Matcher<Ptr<i32>, i32>, i32, 0>(c"std::vector<int>(vec.begin(), vec.end())".p(), Ptr::to(&mut rt::scoped(vector::<i32, allocator<i32>>::with_first_first_2(vec.begin(), vec.end())).0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(),
                        110,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Allocate a second segment while 500 is still set, then remove 500 and add
        // 3000; the empty segment for 500 should be reused for 3000.
        vec.add(2000);
        let allocated_with_two_segments = self.zone().allocation_size();
        expect_gt_2!(
            allocated_with_two_segments.p(),
            allocated_with_one_segment.p(),
            c"allocated_with_two_segments",
            c"allocated_with_one_segment",
            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc",
            116
        );
        vec.remove(500);
        vec.add(3000);
        expect_eq!(
            allocated_with_two_segments.p(),
            Ptr::to(&mut self.zone().allocation_size()),
            usize,
            usize,
            c"allocated_with_two_segments",
            c"zone()->allocation_size()",
            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc",
            119
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_2_matchers::<_, TupleI32I32>(2000, 3000)).call_2::<vector<i32, allocator<i32>>, Matcher<Ptr<i32>, i32>, i32, 0>(c"std::vector<int>(vec.begin(), vec.end())".p(), Ptr::to(&mut rt::scoped(vector::<i32, allocator<i32>>::with_first_first_2(vec.begin(), vec.end())).0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(),
                        121,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // If both segments become empty, both are preserved and reused.
        vec.remove(2000);
        vec.remove(3000);
        vec.add(4000);
        vec.add(5000);
        expect_eq!(
            allocated_with_two_segments.p(),
            Ptr::to(&mut self.zone().allocation_size()),
            usize,
            usize,
            c"allocated_with_two_segments",
            c"zone()->allocation_size()",
            c"../../test/unittests/utils/sparse-bit-vector-unittest.cc",
            128
        );
        expect_that_6!(Ptr::to(&mut rt::scoped(vector::<i32, allocator<i32>>::with_first_first_2(vec.begin(), vec.end())).0), elements_are_with_2_matchers::<_, TupleI32I32>(4000, 5000), vector<i32, allocator<i32>>, c"std::vector<int>(vec.begin(), vec.end())", c"../../test/unittests/utils/sparse-bit-vector-unittest.cc", 130);
    }
}

pub static SPARSE_BIT_VECTOR_TEST_REUSE_EMPTY_SEGMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sparse_bit_vector_test_reuse_empty_segments_test_test_info() {
    *SPARSE_BIT_VECTOR_TEST_REUSE_EMPTY_SEGMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SparseBitVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReuseEmptySegments".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 96)).0), get_type_id_sparse_bit_vector_test(), SuiteApiResolver::<SparseBitVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(), 96), SuiteApiResolver::<SparseBitVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/utils/sparse-bit-vector-unittest.cc".p(), 96), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSparseBitVectorTestReuseEmptySegmentsTest>(TestFactoryImpl::<SparseBitVectorTestReuseEmptySegmentsTest>::new_sparse_bit_vector_test_reuse_empty_segments_test())).0).release().cast())
    };
}

impl SparseBitVectorTestReuseEmptySegmentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SparseBitVectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SPARSE_BIT_VECTOR_TEST_REUSE_EMPTY_SEGMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SparseBitVectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseBitVectorTestReuseEmptySegmentsTestVtable {
    pub destroy: unsafe fn(*mut SparseBitVectorTestReuseEmptySegmentsTest),
    pub delete: unsafe fn(*mut SparseBitVectorTestReuseEmptySegmentsTest),
    pub set_up: unsafe fn(*mut SparseBitVectorTestReuseEmptySegmentsTest),
    pub tear_down: unsafe fn(*mut SparseBitVectorTestReuseEmptySegmentsTest),
    pub test_body: unsafe fn(*mut SparseBitVectorTestReuseEmptySegmentsTest),
    pub setup: unsafe fn(*mut SparseBitVectorTestReuseEmptySegmentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPARSE_BIT_VECTOR_TEST_REUSE_EMPTY_SEGMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<SparseBitVectorTestReuseEmptySegmentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SparseBitVectorTestReuseEmptySegmentsTestVtable {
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
