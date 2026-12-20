// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/v8-memory-span-unittest.cc

use crate::lib::array::{Array0_3, array};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrMemorySpanTestEmptyTest, UniquePtrMemorySpanTestImplicitConversionsTest,
    UniquePtrMemorySpanTestReservedTest, UniquePtrMemorySpanTestSimpleTest, allocator, make_unique,
};
use crate::lib::span::span;
use crate::lib::string::basic_string;
use crate::lib::vector::VectorI32Allocator;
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
pub struct MemorySpanTestSimpleTest {
    pub base: Test,
}

impl MemorySpanTestSimpleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            v = VectorI32Allocator::construct_from_initializer_list(initializer_list::<i32> {
                __begin: &[1i32, 2, 3, 4, 5, 6, 7, 8, 9, 10] as *const [i32; 10] as *const i32,
                __size: 10
            })
        );
        let span = <span<i32>>::with_first_i32(VectorI32Allocator::begin(v), VectorI32Allocator::end(v));
        let mut count: i32 = 0;
        let mut sum: i32 = 0;
        for i in rt::values(span.begin().__i, span.end_2().__i) {
            count = count.wrapping_add(1);
            sum = sum.wrapping_add(i);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"10".as_ptr(), c"count".as_ptr(), &10, &raw const count);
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
                        c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"55".as_ptr(), c"sum".as_ptr(), &55, &raw const sum);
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
                        c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                        28,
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
    *TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrMemorySpanTestSimpleTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"MemorySpanTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Simple".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        17,
                    );
                    t_2.live()
                },
                get_test_type_id(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                    17,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                    17,
                ),
                UniquePtrMemorySpanTestSimpleTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<MemorySpanTestSimpleTest>>(
                        TestFactoryImplVtable::<MemorySpanTestSimpleTest>::new_memory_span_test_simple_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl MemorySpanTestSimpleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MEMORY_SPAN_TEST_SIMPLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTestSimpleTestVtable {
    pub destroy: unsafe fn(*mut MemorySpanTestSimpleTest),
    pub delete: unsafe fn(*mut MemorySpanTestSimpleTest),
    pub set_up: unsafe fn(*mut MemorySpanTestSimpleTest),
    pub tear_down: unsafe fn(*mut MemorySpanTestSimpleTest),
    pub test_body: unsafe fn(*mut MemorySpanTestSimpleTest),
    pub setup: unsafe fn(*mut MemorySpanTestSimpleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_SPAN_TEST_SIMPLE_TEST_VTABLE: rt::Const<(rt::VTable<MemorySpanTestSimpleTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemorySpanTestSimpleTestVtable {
            destroy: MemorySpanTestSimpleTest::destroy,
            delete: |p0| unsafe {
                MemorySpanTestSimpleTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MemorySpanTestSimpleTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTestEmptyTest {
    pub base: Test,
}

impl MemorySpanTestEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorI32Allocator, empty = VectorI32Allocator::new());
        let span = <span<i32>>::with_first_i32(
            VectorI32Allocator::begin(&raw mut empty),
            VectorI32Allocator::end(&raw mut empty),
        );
        let mut count: i32 = 0;
        for i in rt::values(span.begin().__i, span.end_2().__i) {
            count = count.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"0".as_ptr(), c"count".as_ptr(), &0, &raw const count);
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
                        c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MEMORY_SPAN_TEST_EMPTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_memory_span_test_empty_test_test_info() {
    *MEMORY_SPAN_TEST_EMPTY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMemorySpanTestEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MemorySpanTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    31,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                31,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                31,
            ),
            UniquePtrMemorySpanTestEmptyTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<MemorySpanTestEmptyTest>>(TestFactoryImplVtable::<
                        MemorySpanTestEmptyTest,
                    >::new_memory_span_test_empty_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemorySpanTestEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MEMORY_SPAN_TEST_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTestEmptyTestVtable {
    pub destroy: unsafe fn(*mut MemorySpanTestEmptyTest),
    pub delete: unsafe fn(*mut MemorySpanTestEmptyTest),
    pub set_up: unsafe fn(*mut MemorySpanTestEmptyTest),
    pub tear_down: unsafe fn(*mut MemorySpanTestEmptyTest),
    pub test_body: unsafe fn(*mut MemorySpanTestEmptyTest),
    pub setup: unsafe fn(*mut MemorySpanTestEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_SPAN_TEST_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<MemorySpanTestEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemorySpanTestEmptyTestVtable {
            destroy: MemorySpanTestEmptyTest::destroy,
            delete: |p0| unsafe {
                MemorySpanTestEmptyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MemorySpanTestEmptyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTestReservedTest {
    pub base: Test,
}

impl MemorySpanTestReservedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorI32Allocator, ready = VectorI32Allocator::new());
        VectorI32Allocator::reserve(&raw mut ready, 10);
        let span = <span<i32>>::with_first_i32(
            VectorI32Allocator::begin(&raw mut ready),
            VectorI32Allocator::end(&raw mut ready),
        );
        let mut count: i32 = 0;
        for i in rt::values(span.begin().__i, span.end_2().__i) {
            count = count.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"0".as_ptr(), c"count".as_ptr(), &0, &raw const count);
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
                        c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MEMORY_SPAN_TEST_RESERVED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_memory_span_test_reserved_test_test_info() {
    *MEMORY_SPAN_TEST_RESERVED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMemorySpanTestReservedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MemorySpanTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Reserved".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    43,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                43,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                43,
            ),
            UniquePtrMemorySpanTestReservedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MemorySpanTestReservedTest>>(
                    TestFactoryImplVtable::<MemorySpanTestReservedTest>::new_memory_span_test_reserved_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemorySpanTestReservedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MEMORY_SPAN_TEST_RESERVED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTestReservedTestVtable {
    pub destroy: unsafe fn(*mut MemorySpanTestReservedTest),
    pub delete: unsafe fn(*mut MemorySpanTestReservedTest),
    pub set_up: unsafe fn(*mut MemorySpanTestReservedTest),
    pub tear_down: unsafe fn(*mut MemorySpanTestReservedTest),
    pub test_body: unsafe fn(*mut MemorySpanTestReservedTest),
    pub setup: unsafe fn(*mut MemorySpanTestReservedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_SPAN_TEST_RESERVED_TEST_VTABLE: rt::Const<(rt::VTable<MemorySpanTestReservedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemorySpanTestReservedTestVtable {
            destroy: MemorySpanTestReservedTest::destroy,
            delete: |p0| unsafe {
                MemorySpanTestReservedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MemorySpanTestReservedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTestImplicitConversionsTest {
    pub base: Test,
}

impl MemorySpanTestImplicitConversionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let test = MemorySpanTestImplicitConversionsTestTestBodyClosure { _empty: 0 };
        {
            let mut a: [i32; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
            MemorySpanTestImplicitConversionsTestTestBodyClosure::call(
                &raw const test,
                &<span<i32>>::from_arr_array_ref::<10>(&raw mut a),
                10,
                55,
            );
        }
        let mut a = array::<i32, 10> { __elems: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10] };
        MemorySpanTestImplicitConversionsTestTestBodyClosure::call(
            &raw const test,
            &<span<i32>>::from_array::<array<i32, 10>, 10>(&raw mut a),
            10,
            55,
        );
        {
            rt::object!(
                v = VectorI32Allocator::construct_from_initializer_list(initializer_list::<i32> {
                    __begin: &[1i32, 2, 3, 4, 5, 6, 7, 8, 9, 10] as *const [i32; 10] as *const i32,
                    __size: 10
                })
            );
            MemorySpanTestImplicitConversionsTestTestBodyClosure::call(
                &raw const test,
                &<span<i32>>::from_r_ref::<VectorI32Allocator>(v),
                10,
                55,
            );
        }
        {
            let mut empty = rt::room!(Array0_3<i32, 4>);
            MemorySpanTestImplicitConversionsTestTestBodyClosure::call(
                &raw const test,
                &<span<i32>>::from_array::<Array0_3<i32, 4>, 0>(&raw mut empty),
                0,
                0,
            );
        }
        {
            rt::scoped!(VectorI32Allocator, empty = VectorI32Allocator::new());
            MemorySpanTestImplicitConversionsTestTestBodyClosure::call(
                &raw const test,
                &<span<i32>>::from_r_ref::<VectorI32Allocator>(&raw mut empty),
                0,
                0,
            );
        }
        {
            rt::scoped!(VectorI32Allocator, ready = VectorI32Allocator::new());
            VectorI32Allocator::reserve(&raw mut ready, 10);
            MemorySpanTestImplicitConversionsTestTestBodyClosure::call(
                &raw const test,
                &<span<i32>>::from_r_ref::<VectorI32Allocator>(&raw mut ready),
                0,
                0,
            );
        }
    }
}

pub static MEMORY_SPAN_TEST_IMPLICIT_CONVERSIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_memory_span_test_implicit_conversions_test_test_info() {
    *MEMORY_SPAN_TEST_IMPLICIT_CONVERSIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMemorySpanTestImplicitConversionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MemorySpanTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ImplicitConversions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    56,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                56,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                56,
            ),
            UniquePtrMemorySpanTestImplicitConversionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MemorySpanTestImplicitConversionsTest>>(TestFactoryImplVtable::<MemorySpanTestImplicitConversionsTest>::new_memory_span_test_implicit_conversions_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTestImplicitConversionsTestTestBodyClosure {
    pub _empty: u8,
}

impl MemorySpanTestImplicitConversionsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, span: *const span<i32>, expected_count: i32, expected_sum: i32) {
        let mut count: i32 = 0;
        let mut sum: i32 = 0;
        for i in rt::values((*span).begin().__i, (*span).end_2().__i) {
            count = count.wrapping_add(1);
            sum = sum.wrapping_add(i);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"expected_count".as_ptr(),
                c"count".as_ptr(),
                &raw const expected_count,
                &raw const count,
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
                        c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                        65,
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
                c"expected_sum".as_ptr(),
                c"sum".as_ptr(),
                &raw const expected_sum,
                &raw const sum,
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
                        c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

impl MemorySpanTestImplicitConversionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MEMORY_SPAN_TEST_IMPLICIT_CONVERSIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTestImplicitConversionsTestVtable {
    pub destroy: unsafe fn(*mut MemorySpanTestImplicitConversionsTest),
    pub delete: unsafe fn(*mut MemorySpanTestImplicitConversionsTest),
    pub set_up: unsafe fn(*mut MemorySpanTestImplicitConversionsTest),
    pub tear_down: unsafe fn(*mut MemorySpanTestImplicitConversionsTest),
    pub test_body: unsafe fn(*mut MemorySpanTestImplicitConversionsTest),
    pub setup: unsafe fn(*mut MemorySpanTestImplicitConversionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_SPAN_TEST_IMPLICIT_CONVERSIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<MemorySpanTestImplicitConversionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemorySpanTestImplicitConversionsTestVtable {
        destroy: MemorySpanTestImplicitConversionsTest::destroy,
        delete: |p0| unsafe {
            MemorySpanTestImplicitConversionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemorySpanTestImplicitConversionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
