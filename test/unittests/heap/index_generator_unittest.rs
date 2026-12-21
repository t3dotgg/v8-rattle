// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/index-generator-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrIndexGeneratorTestEmptyTest, UniquePtrIndexGeneratorTestGetNextTest, allocator, make_unique,
};
use crate::lib::optional::{NULLOPT_STATIC, nullopt_t, optional_2};
use crate::lib::string::string;
use crate::src::heap::index_generator::IndexGenerator;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_2,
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
pub struct IndexGeneratorTestEmptyTest {
    pub base: Test,
}

rt::derives!(IndexGeneratorTestEmptyTest, base: Test);

impl IndexGeneratorTestEmptyTest {
    pub unsafe fn test_body(&self) {
        rt::object!(gen_ = IndexGenerator::construct(0));
        expect_eq_2!(
            NULLOPT_STATIC.p(),
            Ptr::to(&mut gen_.get_next()),
            nullopt_t,
            optional_2<usize>,
            c"std::nullopt",
            c"gen.GetNext()",
            c"../../test/unittests/heap/index-generator-unittest.cc",
            17
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IndexGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Empty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/index-generator-unittest.cc".p(),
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
                c"../../test/unittests/heap/index-generator-unittest.cc".p(),
                14,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/index-generator-unittest.cc".p(),
                14,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIndexGeneratorTestEmptyTest>(
                    TestFactoryImpl::<IndexGeneratorTestEmptyTest>::new_index_generator_test_empty_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IndexGeneratorTestEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(INDEX_GENERATOR_TEST_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexGeneratorTestEmptyTestVtable {
    pub destroy: unsafe fn(*mut IndexGeneratorTestEmptyTest),
    pub delete: unsafe fn(*mut IndexGeneratorTestEmptyTest),
    pub set_up: unsafe fn(*mut IndexGeneratorTestEmptyTest),
    pub tear_down: unsafe fn(*mut IndexGeneratorTestEmptyTest),
    pub test_body: unsafe fn(*mut IndexGeneratorTestEmptyTest),
    pub setup: unsafe fn(*mut IndexGeneratorTestEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INDEX_GENERATOR_TEST_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<IndexGeneratorTestEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IndexGeneratorTestEmptyTestVtable {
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
pub struct IndexGeneratorTestGetNextTest {
    pub base: Test,
}

rt::derives!(IndexGeneratorTestGetNextTest, base: Test);

impl IndexGeneratorTestGetNextTest {
    pub unsafe fn test_body(&self) {
        rt::object!(gen_ = IndexGenerator::construct(11));
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional::<u32, usize>(c"0U".p(), c"gen.GetNext()".p(), Ptr::to(&mut 0), Ptr::to(&mut gen_.get_next())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/index-generator-unittest.cc".p(),
                        23,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional::<u32, usize>(c"5U".p(), c"gen.GetNext()".p(), Ptr::to(&mut 5), Ptr::to(&mut gen_.get_next())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/index-generator-unittest.cc".p(),
                        24,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional::<u32, usize>(c"2U".p(), c"gen.GetNext()".p(), Ptr::to(&mut 2), Ptr::to(&mut gen_.get_next())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/index-generator-unittest.cc".p(),
                        25,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional::<u32, usize>(c"8U".p(), c"gen.GetNext()".p(), Ptr::to(&mut 8), Ptr::to(&mut gen_.get_next())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/index-generator-unittest.cc".p(),
                        26,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional::<u32, usize>(c"1U".p(), c"gen.GetNext()".p(), Ptr::to(&mut 1), Ptr::to(&mut gen_.get_next())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/index-generator-unittest.cc".p(),
                        27,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional::<u32, usize>(c"3U".p(), c"gen.GetNext()".p(), Ptr::to(&mut 3), Ptr::to(&mut gen_.get_next())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/index-generator-unittest.cc".p(),
                        28,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional::<u32, usize>(c"6U".p(), c"gen.GetNext()".p(), Ptr::to(&mut 6), Ptr::to(&mut gen_.get_next())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/index-generator-unittest.cc".p(),
                        29,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional::<u32, usize>(c"9U".p(), c"gen.GetNext()".p(), Ptr::to(&mut 9), Ptr::to(&mut gen_.get_next())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/index-generator-unittest.cc".p(),
                        30,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional::<u32, usize>(c"4U".p(), c"gen.GetNext()".p(), Ptr::to(&mut 4), Ptr::to(&mut gen_.get_next())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/index-generator-unittest.cc".p(),
                        31,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional::<u32, usize>(c"7U".p(), c"gen.GetNext()".p(), Ptr::to(&mut 7), Ptr::to(&mut gen_.get_next())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/index-generator-unittest.cc".p(),
                        32,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional::<u32, usize>(c"10U".p(), c"gen.GetNext()".p(), Ptr::to(&mut 10), Ptr::to(&mut gen_.get_next())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/index-generator-unittest.cc".p(),
                        33,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(
            NULLOPT_STATIC.p(),
            Ptr::to(&mut gen_.get_next()),
            nullopt_t,
            optional_2<usize>,
            c"std::nullopt",
            c"gen.GetNext()",
            c"../../test/unittests/heap/index-generator-unittest.cc",
            34
        );
    }
}

pub static INDEX_GENERATOR_TEST_GET_NEXT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_index_generator_test_get_next_test_test_info() {
    *INDEX_GENERATOR_TEST_GET_NEXT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IndexGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GetNext".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/index-generator-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    20,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/index-generator-unittest.cc".p(),
                20,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/index-generator-unittest.cc".p(),
                20,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIndexGeneratorTestGetNextTest>(
                    TestFactoryImpl::<IndexGeneratorTestGetNextTest>::new_index_generator_test_get_next_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IndexGeneratorTestGetNextTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(INDEX_GENERATOR_TEST_GET_NEXT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexGeneratorTestGetNextTestVtable {
    pub destroy: unsafe fn(*mut IndexGeneratorTestGetNextTest),
    pub delete: unsafe fn(*mut IndexGeneratorTestGetNextTest),
    pub set_up: unsafe fn(*mut IndexGeneratorTestGetNextTest),
    pub tear_down: unsafe fn(*mut IndexGeneratorTestGetNextTest),
    pub test_body: unsafe fn(*mut IndexGeneratorTestGetNextTest),
    pub setup: unsafe fn(*mut IndexGeneratorTestGetNextTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INDEX_GENERATOR_TEST_GET_NEXT_TEST_VTABLE: rt::Const<(rt::VTable<IndexGeneratorTestGetNextTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IndexGeneratorTestGetNextTestVtable {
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
