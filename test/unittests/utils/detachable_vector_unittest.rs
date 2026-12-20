// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/utils/detachable-vector-unittest.cc

use crate::lib::memory::{
    UniquePtrDetachableVectorAfterFreeIsEmptyTest, UniquePtrDetachableVectorConstructIsEmptyTest,
    UniquePtrDetachableVectorDetachLeaksBackingStoreTest, UniquePtrDetachableVectorPushAddsElementTest,
    UniquePtrDetachableVectorPushAndPopWithReallocationTest, UniquePtrDetachableVectorShrinkToFitTest, allocator,
    make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::utils::detachable_vector::{DetachableVector, DetachableVectorBase, MINIMUM_CAPACITY};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_true_3,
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
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorConstructIsEmptyTest {
    pub base: Test,
}

impl DetachableVectorConstructIsEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(DetachableVector<i32>, v = DetachableVector::<i32>::new());
        let empty_size: usize = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"empty_size".as_ptr(),
                c"v.size()".as_ptr(),
                &raw const empty_size,
                &DetachableVectorBase::size(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        16,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        expect_true_3!(
            DetachableVectorBase::empty(&raw const v.base),
            c"../../test/unittests/utils/detachable-vector-unittest.cc",
            c"v.empty()"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDetachableVectorConstructIsEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DetachableVector".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConstructIsEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    12,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                12,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                12,
            ),
            UniquePtrDetachableVectorConstructIsEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DetachableVectorConstructIsEmptyTest>>(TestFactoryImplVtable::<DetachableVectorConstructIsEmptyTest>::new_detachable_vector_construct_is_empty_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DetachableVectorConstructIsEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DETACHABLE_VECTOR_CONSTRUCT_IS_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorConstructIsEmptyTestVtable {
    pub destroy: unsafe fn(*mut DetachableVectorConstructIsEmptyTest),
    pub delete: unsafe fn(*mut DetachableVectorConstructIsEmptyTest),
    pub set_up: unsafe fn(*mut DetachableVectorConstructIsEmptyTest),
    pub tear_down: unsafe fn(*mut DetachableVectorConstructIsEmptyTest),
    pub test_body: unsafe fn(*mut DetachableVectorConstructIsEmptyTest),
    pub setup: unsafe fn(*mut DetachableVectorConstructIsEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DETACHABLE_VECTOR_CONSTRUCT_IS_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<DetachableVectorConstructIsEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DetachableVectorConstructIsEmptyTestVtable {
        destroy: DetachableVectorConstructIsEmptyTest::destroy,
        delete: |p0| unsafe {
            DetachableVectorConstructIsEmptyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DetachableVectorConstructIsEmptyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorPushAddsElementTest {
    pub base: Test,
}

impl DetachableVectorPushAddsElementTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(DetachableVector<i32>, v = DetachableVector::<i32>::new());
        DetachableVector::<i32>::push_back(&raw mut v, &1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"v.front()".as_ptr(),
                &1,
                DetachableVector::<i32>::front(&raw const v),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        25,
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
                c"v.back()".as_ptr(),
                &1,
                DetachableVector::<i32>::back(&raw const v),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        26,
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
                c"v.at(0)".as_ptr(),
                &1,
                DetachableVector::<i32>::at(&raw const v, 0),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let one_size: usize = 1;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"one_size".as_ptr(),
                c"v.size()".as_ptr(),
                &raw const one_size,
                &DetachableVectorBase::size(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DetachableVectorBase::empty(&raw const v.base)),
                    expected_result: false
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
                            __data: c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        30,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static DETACHABLE_VECTOR_PUSH_ADDS_ELEMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_detachable_vector_push_adds_element_test_test_info() {
    *DETACHABLE_VECTOR_PUSH_ADDS_ELEMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDetachableVectorPushAddsElementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DetachableVector".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PushAddsElement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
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
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                20,
            ),
            UniquePtrDetachableVectorPushAddsElementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DetachableVectorPushAddsElementTest>>(TestFactoryImplVtable::<DetachableVectorPushAddsElementTest>::new_detachable_vector_push_adds_element_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DetachableVectorPushAddsElementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DETACHABLE_VECTOR_PUSH_ADDS_ELEMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorPushAddsElementTestVtable {
    pub destroy: unsafe fn(*mut DetachableVectorPushAddsElementTest),
    pub delete: unsafe fn(*mut DetachableVectorPushAddsElementTest),
    pub set_up: unsafe fn(*mut DetachableVectorPushAddsElementTest),
    pub tear_down: unsafe fn(*mut DetachableVectorPushAddsElementTest),
    pub test_body: unsafe fn(*mut DetachableVectorPushAddsElementTest),
    pub setup: unsafe fn(*mut DetachableVectorPushAddsElementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DETACHABLE_VECTOR_PUSH_ADDS_ELEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<DetachableVectorPushAddsElementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DetachableVectorPushAddsElementTestVtable {
        destroy: DetachableVectorPushAddsElementTest::destroy,
        delete: |p0| unsafe {
            DetachableVectorPushAddsElementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DetachableVectorPushAddsElementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorAfterFreeIsEmptyTest {
    pub base: Test,
}

impl DetachableVectorAfterFreeIsEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(DetachableVector<i32>, v = DetachableVector::<i32>::new());
        DetachableVector::<i32>::push_back(&raw mut v, &1);
        DetachableVector::<i32>::free(&raw mut v);
        let empty_size: usize = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"empty_size".as_ptr(),
                c"v.size()".as_ptr(),
                &raw const empty_size,
                &DetachableVectorBase::size(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DetachableVectorBase::empty(&raw const v.base)),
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
                            __data: c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        41,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.empty()".as_ptr(),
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
    }
}

pub static DETACHABLE_VECTOR_AFTER_FREE_IS_EMPTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_detachable_vector_after_free_is_empty_test_test_info() {
    *DETACHABLE_VECTOR_AFTER_FREE_IS_EMPTY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDetachableVectorAfterFreeIsEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DetachableVector".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AfterFreeIsEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    33,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                33,
            ),
            UniquePtrDetachableVectorAfterFreeIsEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DetachableVectorAfterFreeIsEmptyTest>>(TestFactoryImplVtable::<DetachableVectorAfterFreeIsEmptyTest>::new_detachable_vector_after_free_is_empty_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DetachableVectorAfterFreeIsEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DETACHABLE_VECTOR_AFTER_FREE_IS_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorAfterFreeIsEmptyTestVtable {
    pub destroy: unsafe fn(*mut DetachableVectorAfterFreeIsEmptyTest),
    pub delete: unsafe fn(*mut DetachableVectorAfterFreeIsEmptyTest),
    pub set_up: unsafe fn(*mut DetachableVectorAfterFreeIsEmptyTest),
    pub tear_down: unsafe fn(*mut DetachableVectorAfterFreeIsEmptyTest),
    pub test_body: unsafe fn(*mut DetachableVectorAfterFreeIsEmptyTest),
    pub setup: unsafe fn(*mut DetachableVectorAfterFreeIsEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DETACHABLE_VECTOR_AFTER_FREE_IS_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<DetachableVectorAfterFreeIsEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DetachableVectorAfterFreeIsEmptyTestVtable {
        destroy: DetachableVectorAfterFreeIsEmptyTest::destroy,
        delete: |p0| unsafe {
            DetachableVectorAfterFreeIsEmptyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DetachableVectorAfterFreeIsEmptyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// This test relies on ASAN to detect leaks and double-frees.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorDetachLeaksBackingStoreTest {
    pub base: Test,
}

impl DetachableVectorDetachLeaksBackingStoreTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(DetachableVector<i32>, v = DetachableVector::<i32>::new());
        rt::scoped!(DetachableVector<i32>, v2 = DetachableVector::<i32>::new());
        let one_size: usize = 1;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DetachableVectorBase::empty(&raw const v2.base)),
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
                            __data: c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        50,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v2.empty()".as_ptr(),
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
        // Force allocation of the backing store.
        DetachableVector::<i32>::push_back(&raw mut v, &1);
        // Bit-copy the data structure.
        rt::memcpy_inline(
            &raw mut v2 as *mut rt::c_void,
            &raw mut v as *const rt::c_void,
            size_of::<DetachableVector<i32>>(),
        );
        // The backing store should be leaked here - free was not called.
        DetachableVectorBase::detach(&raw mut v.base);
        // We have transferred the backing store to the second vector.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"one_size".as_ptr(),
                c"v2.size()".as_ptr(),
                &raw const one_size,
                &DetachableVectorBase::size(&raw const v2.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DetachableVectorBase::empty(&raw const v.base)),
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
                            __data: c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        61,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.empty()".as_ptr(),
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
        // The destructor of v2 will release the backing store.
    }
}

pub static DETACHABLE_VECTOR_DETACH_LEAKS_BACKING_STORE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_detachable_vector_detach_leaks_backing_store_test_test_info() {
    *DETACHABLE_VECTOR_DETACH_LEAKS_BACKING_STORE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDetachableVectorDetachLeaksBackingStoreTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DetachableVector".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DetachLeaksBackingStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    45,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                45,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                45,
            ),
            UniquePtrDetachableVectorDetachLeaksBackingStoreTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DetachableVectorDetachLeaksBackingStoreTest>>(TestFactoryImplVtable::<DetachableVectorDetachLeaksBackingStoreTest>::new_detachable_vector_detach_leaks_backing_store_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DetachableVectorDetachLeaksBackingStoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const DETACHABLE_VECTOR_DETACH_LEAKS_BACKING_STORE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // This test relies on ASAN to detect leaks and double-frees.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorDetachLeaksBackingStoreTestVtable {
    pub destroy: unsafe fn(*mut DetachableVectorDetachLeaksBackingStoreTest),
    pub delete: unsafe fn(*mut DetachableVectorDetachLeaksBackingStoreTest),
    pub set_up: unsafe fn(*mut DetachableVectorDetachLeaksBackingStoreTest),
    pub tear_down: unsafe fn(*mut DetachableVectorDetachLeaksBackingStoreTest),
    pub test_body: unsafe fn(*mut DetachableVectorDetachLeaksBackingStoreTest),
    pub setup: unsafe fn(*mut DetachableVectorDetachLeaksBackingStoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DETACHABLE_VECTOR_DETACH_LEAKS_BACKING_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<DetachableVectorDetachLeaksBackingStoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DetachableVectorDetachLeaksBackingStoreTestVtable {
        destroy: DetachableVectorDetachLeaksBackingStoreTest::destroy,
        delete: |p0| unsafe {
            DetachableVectorDetachLeaksBackingStoreTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DetachableVectorDetachLeaksBackingStoreTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorPushAndPopWithReallocationTest {
    pub base: Test,
}

impl DetachableVectorPushAndPopWithReallocationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(DetachableVector<usize>, v = DetachableVector::<usize>::new());
        let minimum_capacity = *MINIMUM_CAPACITY.p();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"v.capacity()".as_ptr(),
                &0,
                &DetachableVectorBase::capacity(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"v.size()".as_ptr(),
                &0,
                &DetachableVectorBase::size(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        DetachableVector::<usize>::push_back(&raw mut v, &0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kMinimumCapacity".as_ptr(),
                c"v.capacity()".as_ptr(),
                &raw const minimum_capacity,
                &DetachableVectorBase::capacity(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"v.size()".as_ptr(),
                &1,
                &DetachableVectorBase::size(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Push values until the reallocation happens.
        let mut i: usize = 1;
        while i <= minimum_capacity {
            DetachableVector::<usize>::push_back(&raw mut v, &raw const i);
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"2 * kMinimumCapacity".as_ptr(),
                c"v.capacity()".as_ptr(),
                &2usize.wrapping_mul(minimum_capacity),
                &DetachableVectorBase::capacity(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kMinimumCapacity + 1".as_ptr(),
                c"v.size()".as_ptr(),
                &minimum_capacity.wrapping_add(1),
                &DetachableVectorBase::size(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kMinimumCapacity".as_ptr(),
                c"v.back()".as_ptr(),
                &raw const minimum_capacity,
                DetachableVector::<usize>::back(&raw const v),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        DetachableVectorBase::pop_back(&raw mut v.base);
        DetachableVector::<usize>::push_back(&raw mut v, &100);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"100u".as_ptr(),
                c"v.back()".as_ptr(),
                &100,
                DetachableVector::<usize>::back(&raw const v),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        DetachableVectorBase::pop_back(&raw mut v.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kMinimumCapacity - 1".as_ptr(),
                c"v.back()".as_ptr(),
                &minimum_capacity.wrapping_sub(1),
                DetachableVector::<usize>::back(&raw const v),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DETACHABLE_VECTOR_PUSH_AND_POP_WITH_REALLOCATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_detachable_vector_push_and_pop_with_reallocation_test_test_info() {
    *DETACHABLE_VECTOR_PUSH_AND_POP_WITH_REALLOCATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDetachableVectorPushAndPopWithReallocationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DetachableVector".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PushAndPopWithReallocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    66,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                66,
            ),
            UniquePtrDetachableVectorPushAndPopWithReallocationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DetachableVectorPushAndPopWithReallocationTest>>(TestFactoryImplVtable::<DetachableVectorPushAndPopWithReallocationTest>::new_detachable_vector_push_and_pop_with_reallocation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DetachableVectorPushAndPopWithReallocationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const DETACHABLE_VECTOR_PUSH_AND_POP_WITH_REALLOCATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorPushAndPopWithReallocationTestVtable {
    pub destroy: unsafe fn(*mut DetachableVectorPushAndPopWithReallocationTest),
    pub delete: unsafe fn(*mut DetachableVectorPushAndPopWithReallocationTest),
    pub set_up: unsafe fn(*mut DetachableVectorPushAndPopWithReallocationTest),
    pub tear_down: unsafe fn(*mut DetachableVectorPushAndPopWithReallocationTest),
    pub test_body: unsafe fn(*mut DetachableVectorPushAndPopWithReallocationTest),
    pub setup: unsafe fn(*mut DetachableVectorPushAndPopWithReallocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DETACHABLE_VECTOR_PUSH_AND_POP_WITH_REALLOCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<DetachableVectorPushAndPopWithReallocationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DetachableVectorPushAndPopWithReallocationTestVtable {
        destroy: DetachableVectorPushAndPopWithReallocationTest::destroy,
        delete: |p0| unsafe {
            DetachableVectorPushAndPopWithReallocationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DetachableVectorPushAndPopWithReallocationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorShrinkToFitTest {
    pub base: Test,
}

impl DetachableVectorShrinkToFitTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(DetachableVector<usize>, v = DetachableVector::<usize>::new());
        let minimum_capacity = *MINIMUM_CAPACITY.p();
        // shrink_to_fit doesn't affect the empty capacity DetachableVector.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"v.capacity()".as_ptr(),
                &0,
                &DetachableVectorBase::capacity(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        DetachableVector::<usize>::shrink_to_fit(&raw mut v);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"v.capacity()".as_ptr(),
                &0,
                &DetachableVectorBase::capacity(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Do not shrink the buffer if it's smaller than MINIMUM_CAPACITY.
        DetachableVector::<usize>::push_back(&raw mut v, &0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kMinimumCapacity".as_ptr(),
                c"v.capacity()".as_ptr(),
                &raw const minimum_capacity,
                &DetachableVectorBase::capacity(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        DetachableVector::<usize>::shrink_to_fit(&raw mut v);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kMinimumCapacity".as_ptr(),
                c"v.capacity()".as_ptr(),
                &raw const minimum_capacity,
                &DetachableVectorBase::capacity(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Fill items to |v| until the buffer grows twice.
        let mut i: usize = 0;
        while i < 2usize.wrapping_mul(minimum_capacity) {
            DetachableVector::<usize>::push_back(&raw mut v, &raw const i);
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"2 * kMinimumCapacity + 1".as_ptr(),
                c"v.size()".as_ptr(),
                &2usize.wrapping_mul(minimum_capacity).wrapping_add(1),
                &DetachableVectorBase::size(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"4 * kMinimumCapacity".as_ptr(),
                c"v.capacity()".as_ptr(),
                &4usize.wrapping_mul(minimum_capacity),
                &DetachableVectorBase::capacity(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Do not shrink the buffer if the number of unused slots is not large enough.
        DetachableVector::<usize>::shrink_to_fit(&raw mut v);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"2 * kMinimumCapacity + 1".as_ptr(),
                c"v.size()".as_ptr(),
                &2usize.wrapping_mul(minimum_capacity).wrapping_add(1),
                &DetachableVectorBase::size(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"4 * kMinimumCapacity".as_ptr(),
                c"v.capacity()".as_ptr(),
                &4usize.wrapping_mul(minimum_capacity),
                &DetachableVectorBase::capacity(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        DetachableVectorBase::pop_back(&raw mut v.base);
        DetachableVectorBase::pop_back(&raw mut v.base);
        DetachableVector::<usize>::shrink_to_fit(&raw mut v);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"2 * kMinimumCapacity - 1".as_ptr(),
                c"v.size()".as_ptr(),
                &2usize.wrapping_mul(minimum_capacity).wrapping_sub(1),
                &DetachableVectorBase::size(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        122,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"2 * kMinimumCapacity - 1".as_ptr(),
                c"v.capacity()".as_ptr(),
                &2usize.wrapping_mul(minimum_capacity).wrapping_sub(1),
                &DetachableVectorBase::capacity(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DETACHABLE_VECTOR_SHRINK_TO_FIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_detachable_vector_shrink_to_fit_test_test_info() {
    *DETACHABLE_VECTOR_SHRINK_TO_FIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDetachableVectorShrinkToFitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DetachableVector".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ShrinkToFit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    92,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                92,
            ),
            UniquePtrDetachableVectorShrinkToFitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DetachableVectorShrinkToFitTest>>(
                    TestFactoryImplVtable::<DetachableVectorShrinkToFitTest>::new_detachable_vector_shrink_to_fit_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DetachableVectorShrinkToFitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DETACHABLE_VECTOR_SHRINK_TO_FIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorShrinkToFitTestVtable {
    pub destroy: unsafe fn(*mut DetachableVectorShrinkToFitTest),
    pub delete: unsafe fn(*mut DetachableVectorShrinkToFitTest),
    pub set_up: unsafe fn(*mut DetachableVectorShrinkToFitTest),
    pub tear_down: unsafe fn(*mut DetachableVectorShrinkToFitTest),
    pub test_body: unsafe fn(*mut DetachableVectorShrinkToFitTest),
    pub setup: unsafe fn(*mut DetachableVectorShrinkToFitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DETACHABLE_VECTOR_SHRINK_TO_FIT_TEST_VTABLE: rt::Const<
    (rt::VTable<DetachableVectorShrinkToFitTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DetachableVectorShrinkToFitTestVtable {
        destroy: DetachableVectorShrinkToFitTest::destroy,
        delete: |p0| unsafe {
            DetachableVectorShrinkToFitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DetachableVectorShrinkToFitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
