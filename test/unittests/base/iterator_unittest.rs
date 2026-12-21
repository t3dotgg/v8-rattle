// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/iterator-unittest.cc

use std::ptr;
use crate::lib::algorithm::{count, find_ptr};
use crate::lib::deque::{deque, eq};
use crate::lib::memory::{
    UniquePtrIteratorTestIteratorRangeArrayTest, UniquePtrIteratorTestIteratorRangeDequeTest,
    UniquePtrIteratorTestIteratorRangeEmptyTest, UniquePtrIteratorTestIteratorTypeDeductionTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::iterator::{iterator_range, make_iterator_range};
use crate::src::base::macros::arraysize;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false,
    expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::FormatForComparisonPtrI8;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorTestIteratorRangeEmptyTest {
    pub base: Test,
}

rt::derives!(IteratorTestIteratorRangeEmptyTest, base: Test);

impl IteratorTestIteratorRangeEmptyTest {
    pub unsafe fn test_body(&self) {
        let r = iterator_range::<Ptr<i8>>::new();
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_3::<FormatForComparisonPtrI8<Ptr<i8>>>(c"r.begin()".p(), c"r.end()".p(), Ptr::to(&mut r.begin_2()), Ptr::to(&mut r.end_2())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/iterator-unittest.cc".p(),
                        16,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_3::<FormatForComparisonPtrI8<Ptr<i8>>>(c"r.end()".p(), c"r.cend()".p(), Ptr::to(&mut r.end_2()), Ptr::to(&mut r.cend())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/iterator-unittest.cc".p(),
                        17,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_3::<FormatForComparisonPtrI8<Ptr<i8>>>(c"r.begin()".p(), c"r.cbegin()".p(), Ptr::to(&mut r.begin_2()), Ptr::to(&mut r.cbegin())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/iterator-unittest.cc".p(),
                        18,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_true!(r.empty(), c"../../test/unittests/base/iterator-unittest.cc", c"r.empty()", 19);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut r.size()),
            i32,
            isize,
            c"0",
            c"r.size()",
            c"../../test/unittests/base/iterator-unittest.cc",
            20
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IteratorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IteratorRangeEmpty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/iterator-unittest.cc".p(),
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
                c"../../test/unittests/base/iterator-unittest.cc".p(),
                14,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/iterator-unittest.cc".p(),
                14,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIteratorTestIteratorRangeEmptyTest>(
                    TestFactoryImpl::<IteratorTestIteratorRangeEmptyTest>::new_iterator_test_iterator_range_empty_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IteratorTestIteratorRangeEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ITERATOR_TEST_ITERATOR_RANGE_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorTestIteratorRangeEmptyTestVtable {
    pub destroy: unsafe fn(*mut IteratorTestIteratorRangeEmptyTest),
    pub delete: unsafe fn(*mut IteratorTestIteratorRangeEmptyTest),
    pub set_up: unsafe fn(*mut IteratorTestIteratorRangeEmptyTest),
    pub tear_down: unsafe fn(*mut IteratorTestIteratorRangeEmptyTest),
    pub test_body: unsafe fn(*mut IteratorTestIteratorRangeEmptyTest),
    pub setup: unsafe fn(*mut IteratorTestIteratorRangeEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ITERATOR_TEST_ITERATOR_RANGE_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<IteratorTestIteratorRangeEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IteratorTestIteratorRangeEmptyTestVtable {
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
pub struct IteratorTestIteratorRangeArrayTest {
    pub base: Test,
}

rt::derives!(IteratorTestIteratorRangeArrayTest, base: Test);

impl IteratorTestIteratorRangeArrayTest {
    pub unsafe fn test_body(&self) {
        let mut array: [i32; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
        let r1 = iterator_range::with_begin(array[0].p(), array.p().cast::<i32>().add(10));
        for i in rt::values(r1.begin_2(), r1.end_2()) {
            expect_eq_2!(
                array.p().cast::<i32>().offset(i as isize),
                i.p(),
                i32,
                i32,
                c"array[i]",
                c"i",
                c"../../test/unittests/base/iterator-unittest.cc",
                27
            );
        }
        expect_eq!(
            Ptr::to(&mut 10),
            Ptr::to(&mut r1.size()),
            i32,
            isize,
            c"10",
            c"r1.size()",
            c"../../test/unittests/base/iterator-unittest.cc",
            29
        );
        expect_false!(r1.empty(), c"../../test/unittests/base/iterator-unittest.cc", c"r1.empty()", 30);
        let mut i: usize = 0;
        while i < arraysize!(array) {
            {
                expect_eq_2!(
                    r1.index(i as isize),
                    array.p().cast::<i32>().add(i),
                    i32,
                    i32,
                    c"r1[i]",
                    c"array[i]",
                    c"../../test/unittests/base/iterator-unittest.cc",
                    32
                );
            }
            i += 1;
        }
        let r2 = iterator_range::with_begin(array[0].p(), array[0].p());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut r2.size()),
            i32,
            isize,
            c"0",
            c"r2.size()",
            c"../../test/unittests/base/iterator-unittest.cc",
            35
        );
        expect_true!(r2.empty(), c"../../test/unittests/base/iterator-unittest.cc", c"r2.empty()", 36);
        for i in rt::values_in(array.p()) {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"r2.end()".p(), c"std::find(r2.begin(), r2.end(), i)".p(), Ptr::to(&mut r2.end_2()), Ptr::to(&mut find_ptr(r2.begin_2(), r2.end_2(), i))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/iterator-unittest.cc".p(),
                        38,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
}

pub static ITERATOR_TEST_ITERATOR_RANGE_ARRAY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_iterator_test_iterator_range_array_test_test_info() {
    *ITERATOR_TEST_ITERATOR_RANGE_ARRAY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IteratorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IteratorRangeArray".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/iterator-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    23,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/iterator-unittest.cc".p(),
                23,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/iterator-unittest.cc".p(),
                23,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIteratorTestIteratorRangeArrayTest>(
                    TestFactoryImpl::<IteratorTestIteratorRangeArrayTest>::new_iterator_test_iterator_range_array_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IteratorTestIteratorRangeArrayTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ITERATOR_TEST_ITERATOR_RANGE_ARRAY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorTestIteratorRangeArrayTestVtable {
    pub destroy: unsafe fn(*mut IteratorTestIteratorRangeArrayTest),
    pub delete: unsafe fn(*mut IteratorTestIteratorRangeArrayTest),
    pub set_up: unsafe fn(*mut IteratorTestIteratorRangeArrayTest),
    pub tear_down: unsafe fn(*mut IteratorTestIteratorRangeArrayTest),
    pub test_body: unsafe fn(*mut IteratorTestIteratorRangeArrayTest),
    pub setup: unsafe fn(*mut IteratorTestIteratorRangeArrayTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ITERATOR_TEST_ITERATOR_RANGE_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<IteratorTestIteratorRangeArrayTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IteratorTestIteratorRangeArrayTestVtable {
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
pub struct IteratorTestIteratorRangeDequeTest {
    pub base: Test,
}

rt::derives!(IteratorTestIteratorRangeDequeTest, base: Test);

impl IteratorTestIteratorRangeDequeTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(deque<i32>, c = deque::<i32>::new());
        c.push_back_move::<128>(Ptr::to(&mut 1));
        c.push_back_move::<128>(Ptr::to(&mut 2));
        c.push_back_move::<128>(Ptr::to(&mut 2));
        let r = iterator_range::with_begin(c.begin_mut::<128>(), c.end_mut::<128>());
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut r.size()),
            i32,
            isize,
            c"3",
            c"r.size()",
            c"../../test/unittests/base/iterator-unittest.cc",
            49
        );
        expect_false!(r.empty(), c"../../test/unittests/base/iterator-unittest.cc", c"r.empty()", 50);
        expect_true!(
            eq(c.begin_mut::<128>(), r.begin()),
            c"../../test/unittests/base/iterator-unittest.cc",
            c"c.begin() == r.begin()",
            51
        );
        expect_true!(
            eq(c.end_mut::<128>(), r.end()),
            c"../../test/unittests/base/iterator-unittest.cc",
            c"c.end() == r.end()",
            52
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut count::<_, Ptr<i32>>(r.begin(), r.end(), Ptr::to(&mut 0))),
            i32,
            isize,
            c"0",
            c"std::count(r.begin(), r.end(), 0)",
            c"../../test/unittests/base/iterator-unittest.cc",
            53
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut count::<_, Ptr<i32>>(r.begin(), r.end(), Ptr::to(&mut 1))),
            i32,
            isize,
            c"1",
            c"std::count(r.begin(), r.end(), 1)",
            c"../../test/unittests/base/iterator-unittest.cc",
            54
        );
        expect_eq_2!(
            Ptr::to(&mut 2),
            Ptr::to(&mut count::<_, Ptr<i32>>(r.begin(), r.end(), Ptr::to(&mut 2))),
            i32,
            isize,
            c"2",
            c"std::count(r.begin(), r.end(), 2)",
            c"../../test/unittests/base/iterator-unittest.cc",
            55
        );
    }
}

pub static ITERATOR_TEST_ITERATOR_RANGE_DEQUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_iterator_test_iterator_range_deque_test_test_info() {
    *ITERATOR_TEST_ITERATOR_RANGE_DEQUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IteratorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IteratorRangeDeque".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/iterator-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    42,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/iterator-unittest.cc".p(),
                42,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/iterator-unittest.cc".p(),
                42,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIteratorTestIteratorRangeDequeTest>(
                    TestFactoryImpl::<IteratorTestIteratorRangeDequeTest>::new_iterator_test_iterator_range_deque_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IteratorTestIteratorRangeDequeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ITERATOR_TEST_ITERATOR_RANGE_DEQUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorTestIteratorRangeDequeTestVtable {
    pub destroy: unsafe fn(*mut IteratorTestIteratorRangeDequeTest),
    pub delete: unsafe fn(*mut IteratorTestIteratorRangeDequeTest),
    pub set_up: unsafe fn(*mut IteratorTestIteratorRangeDequeTest),
    pub tear_down: unsafe fn(*mut IteratorTestIteratorRangeDequeTest),
    pub test_body: unsafe fn(*mut IteratorTestIteratorRangeDequeTest),
    pub setup: unsafe fn(*mut IteratorTestIteratorRangeDequeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ITERATOR_TEST_ITERATOR_RANGE_DEQUE_TEST_VTABLE: rt::Const<(
    rt::VTable<IteratorTestIteratorRangeDequeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IteratorTestIteratorRangeDequeTestVtable {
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
pub struct IteratorTestIteratorTypeDeductionTest {
    pub base: Test,
}

rt::derives!(IteratorTestIteratorTypeDeductionTest, base: Test);

impl IteratorTestIteratorTypeDeductionTest {
    pub unsafe fn test_body(&self) {
        let r = iterator_range::<Ptr<i8>>::new();
        let r2 = make_iterator_range(r.begin_2(), r.end_2());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_3::<FormatForComparisonPtrI8<Ptr<i8>>>(c"r2.begin()".p(), c"r.begin()".p(), Ptr::to(&mut r2.begin_2()), Ptr::to(&mut r.begin_2())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/iterator-unittest.cc".p(),
                        61,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_3::<FormatForComparisonPtrI8<Ptr<i8>>>(c"r2.end()".p(), c"r2.end()".p(), Ptr::to(&mut r2.end_2()), Ptr::to(&mut r2.end_2())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/iterator-unittest.cc".p(),
                        62,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let i = r.begin_2();
        let e = r.end_2();
        // Check that this compiles and does the correct thing even if the iterators
        // are lvalues:
        let r3 = make_iterator_range(i, e);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(true),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/base/iterator-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"(std::is_same_v<decltype(r2), decltype(r3)>)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        67,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_3::<FormatForComparisonPtrI8<Ptr<i8>>>(c"r3.begin()".p(), c"r.begin()".p(), Ptr::to(&mut r3.begin_2()), Ptr::to(&mut r.begin_2())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/iterator-unittest.cc".p(),
                        68,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_3::<FormatForComparisonPtrI8<Ptr<i8>>>(c"r3.end()".p(), c"r2.end()".p(), Ptr::to(&mut r3.end_2()), Ptr::to(&mut r2.end_2())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/iterator-unittest.cc".p(),
                    69,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static ITERATOR_TEST_ITERATOR_TYPE_DEDUCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_iterator_test_iterator_type_deduction_test_test_info() {
    *ITERATOR_TEST_ITERATOR_TYPE_DEDUCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"IteratorTypeDeduction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/iterator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 58)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/iterator-unittest.cc".p(), 58), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/iterator-unittest.cc".p(), 58), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIteratorTestIteratorTypeDeductionTest>(TestFactoryImpl::<IteratorTestIteratorTypeDeductionTest>::new_iterator_test_iterator_type_deduction_test())).0).release().cast())
    };
}

impl IteratorTestIteratorTypeDeductionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ITERATOR_TEST_ITERATOR_TYPE_DEDUCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorTestIteratorTypeDeductionTestVtable {
    pub destroy: unsafe fn(*mut IteratorTestIteratorTypeDeductionTest),
    pub delete: unsafe fn(*mut IteratorTestIteratorTypeDeductionTest),
    pub set_up: unsafe fn(*mut IteratorTestIteratorTypeDeductionTest),
    pub tear_down: unsafe fn(*mut IteratorTestIteratorTypeDeductionTest),
    pub test_body: unsafe fn(*mut IteratorTestIteratorTypeDeductionTest),
    pub setup: unsafe fn(*mut IteratorTestIteratorTypeDeductionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ITERATOR_TEST_ITERATOR_TYPE_DEDUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<IteratorTestIteratorTypeDeductionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IteratorTestIteratorTypeDeductionTestVtable {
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
