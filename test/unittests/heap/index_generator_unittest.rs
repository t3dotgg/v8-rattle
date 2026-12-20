// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/index-generator-unittest.cc

use crate::lib::memory::{
    UniquePtrIndexGeneratorTestEmptyTest, UniquePtrIndexGeneratorTestGetNextTest, allocator, make_unique,
};
use crate::lib::optional::{NULLOPT_STATIC, nullopt_t, optional};
use crate::lib::string::basic_string;
use crate::src::heap::index_generator::IndexGenerator;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexGeneratorTestEmptyTest {
    pub base: Test,
}

impl IndexGeneratorTestEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(gen_ = IndexGenerator::construct(0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<nullopt_t, optional<usize>>(
                &raw mut gtest_ar,
                c"std::nullopt".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                NULLOPT_STATIC.p(),
                &IndexGenerator::get_next(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        17,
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
        rt::temp!(t_4, UniquePtrIndexGeneratorTestEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IndexGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    14,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                14,
            ),
            UniquePtrIndexGeneratorTestEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IndexGeneratorTestEmptyTest>>(
                    TestFactoryImplVtable::<IndexGeneratorTestEmptyTest>::new_index_generator_test_empty_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IndexGeneratorTestEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const INDEX_GENERATOR_TEST_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: IndexGeneratorTestEmptyTestVtable {
            destroy: IndexGeneratorTestEmptyTest::destroy,
            delete: |p0| unsafe {
                IndexGeneratorTestEmptyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: IndexGeneratorTestEmptyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexGeneratorTestGetNextTest {
    pub base: Test,
}

impl IndexGeneratorTestGetNextTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(gen_ = IndexGenerator::construct(11));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_optional::<u32, usize>(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &0,
                &IndexGenerator::get_next(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_optional::<u32, usize>(
                &raw mut gtest_ar,
                c"5U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &5,
                &IndexGenerator::get_next(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_optional::<u32, usize>(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &2,
                &IndexGenerator::get_next(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_optional::<u32, usize>(
                &raw mut gtest_ar,
                c"8U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &8,
                &IndexGenerator::get_next(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        26,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_optional::<u32, usize>(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &1,
                &IndexGenerator::get_next(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_optional::<u32, usize>(
                &raw mut gtest_ar,
                c"3U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &3,
                &IndexGenerator::get_next(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        28,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_optional::<u32, usize>(
                &raw mut gtest_ar,
                c"6U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &6,
                &IndexGenerator::get_next(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_optional::<u32, usize>(
                &raw mut gtest_ar,
                c"9U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &9,
                &IndexGenerator::get_next(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_optional::<u32, usize>(
                &raw mut gtest_ar,
                c"4U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &4,
                &IndexGenerator::get_next(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_optional::<u32, usize>(
                &raw mut gtest_ar,
                c"7U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &7,
                &IndexGenerator::get_next(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        32,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_optional::<u32, usize>(
                &raw mut gtest_ar,
                c"10U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &10,
                &IndexGenerator::get_next(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<nullopt_t, optional<usize>>(
                &raw mut gtest_ar,
                c"std::nullopt".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                NULLOPT_STATIC.p(),
                &IndexGenerator::get_next(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static INDEX_GENERATOR_TEST_GET_NEXT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_index_generator_test_get_next_test_test_info() {
    *INDEX_GENERATOR_TEST_GET_NEXT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIndexGeneratorTestGetNextTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IndexGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetNext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    20,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                20,
            ),
            UniquePtrIndexGeneratorTestGetNextTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IndexGeneratorTestGetNextTest>>(
                    TestFactoryImplVtable::<IndexGeneratorTestGetNextTest>::new_index_generator_test_get_next_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IndexGeneratorTestGetNextTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const INDEX_GENERATOR_TEST_GET_NEXT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: IndexGeneratorTestGetNextTestVtable {
            destroy: IndexGeneratorTestGetNextTest::destroy,
            delete: |p0| unsafe {
                IndexGeneratorTestGetNextTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: IndexGeneratorTestGetNextTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
