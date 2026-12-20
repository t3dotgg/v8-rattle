// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/base/basic-slot-set-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrBasicSlotSetInsertAndLookup1Test, UniquePtrBasicSlotSetInsertAndLookup2Test,
    UniquePtrBasicSlotSetIterateFromHalfwayTest, UniquePtrBasicSlotSetIterateTest,
    UniquePtrBasicSlotSetRemoveRangeTest, UniquePtrBasicSlotSetRemoveTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetAccessMode, EmptyBucketMode, SlotCallbackResult};
use crate::src::heap::cppgc_internal::remembered_set::Call;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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

pub const TEST_GRANULARITY: usize = size_of::<*mut rt::c_void>();

pub const TEST_PAGE_SIZE: usize = 1 << 17;

pub const BUCKETS_TEST_PAGE: usize = 16;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetInsertAndLookup1Test {
    pub base: Test,
}

impl BasicSlotSetInsertAndLookup1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let set = BasicSlotSet::<8>::allocate(BUCKETS_TEST_PAGE);
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(BasicSlotSet::<8>::lookup(set, i)),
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
                                __data: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                __size: 57,
                                _of: std::marker::PhantomData,
                            },
                            24,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"set->Lookup(i)".as_ptr(),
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
            i += TEST_GRANULARITY;
        }
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            BasicSlotSet::<8>::insert::<{ BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 }>(set, i);
            i += TEST_GRANULARITY;
        }
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(BasicSlotSet::<8>::lookup(set, i)),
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
                                __data: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                __size: 57,
                                _of: std::marker::PhantomData,
                            },
                            30,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"set->Lookup(i)".as_ptr(),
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
            i += TEST_GRANULARITY;
        }
        BasicSlotSet::<8>::delete(set);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBasicSlotSetInsertAndLookup1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"BasicSlotSet".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InsertAndLookup1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    21,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                21,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                21,
            ),
            UniquePtrBasicSlotSetInsertAndLookup1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BasicSlotSetInsertAndLookup1Test>>(TestFactoryImplVtable::<BasicSlotSetInsertAndLookup1Test>::new_basic_slot_set_insert_and_lookup1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BasicSlotSetInsertAndLookup1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BASIC_SLOT_SET_INSERT_AND_LOOKUP1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetInsertAndLookup1TestVtable {
    pub destroy: unsafe fn(*mut BasicSlotSetInsertAndLookup1Test),
    pub delete: unsafe fn(*mut BasicSlotSetInsertAndLookup1Test),
    pub set_up: unsafe fn(*mut BasicSlotSetInsertAndLookup1Test),
    pub tear_down: unsafe fn(*mut BasicSlotSetInsertAndLookup1Test),
    pub test_body: unsafe fn(*mut BasicSlotSetInsertAndLookup1Test),
    pub setup: unsafe fn(*mut BasicSlotSetInsertAndLookup1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BASIC_SLOT_SET_INSERT_AND_LOOKUP1_TEST_VTABLE: rt::Const<(
    rt::VTable<BasicSlotSetInsertAndLookup1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BasicSlotSetInsertAndLookup1TestVtable {
        destroy: BasicSlotSetInsertAndLookup1Test::destroy,
        delete: |p0| unsafe {
            BasicSlotSetInsertAndLookup1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BasicSlotSetInsertAndLookup1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetInsertAndLookup2Test {
    pub base: Test,
}

impl BasicSlotSetInsertAndLookup2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let set = BasicSlotSet::<8>::allocate(BUCKETS_TEST_PAGE);
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            if i % 7 == 0 {
                BasicSlotSet::<8>::insert::<{ BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 }>(set, i);
            }
            i += TEST_GRANULARITY;
        }
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            if i % 7 == 0 {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(BasicSlotSet::<8>::lookup(set, i)),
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
                                    __data: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size: 57,
                                    _of: std::marker::PhantomData,
                                },
                                44,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(i)".as_ptr(),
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
            } else {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(BasicSlotSet::<8>::lookup(set, i)),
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
                                    __data: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size: 57,
                                    _of: std::marker::PhantomData,
                                },
                                46,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(i)".as_ptr(),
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
            i += TEST_GRANULARITY;
        }
        BasicSlotSet::<8>::delete(set);
    }
}

pub static BASIC_SLOT_SET_INSERT_AND_LOOKUP2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_basic_slot_set_insert_and_lookup2_test_test_info() {
    *BASIC_SLOT_SET_INSERT_AND_LOOKUP2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBasicSlotSetInsertAndLookup2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"BasicSlotSet".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InsertAndLookup2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                35,
            ),
            UniquePtrBasicSlotSetInsertAndLookup2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BasicSlotSetInsertAndLookup2Test>>(TestFactoryImplVtable::<BasicSlotSetInsertAndLookup2Test>::new_basic_slot_set_insert_and_lookup2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BasicSlotSetInsertAndLookup2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BASIC_SLOT_SET_INSERT_AND_LOOKUP2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetInsertAndLookup2TestVtable {
    pub destroy: unsafe fn(*mut BasicSlotSetInsertAndLookup2Test),
    pub delete: unsafe fn(*mut BasicSlotSetInsertAndLookup2Test),
    pub set_up: unsafe fn(*mut BasicSlotSetInsertAndLookup2Test),
    pub tear_down: unsafe fn(*mut BasicSlotSetInsertAndLookup2Test),
    pub test_body: unsafe fn(*mut BasicSlotSetInsertAndLookup2Test),
    pub setup: unsafe fn(*mut BasicSlotSetInsertAndLookup2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BASIC_SLOT_SET_INSERT_AND_LOOKUP2_TEST_VTABLE: rt::Const<(
    rt::VTable<BasicSlotSetInsertAndLookup2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BasicSlotSetInsertAndLookup2TestVtable {
        destroy: BasicSlotSetInsertAndLookup2Test::destroy,
        delete: |p0| unsafe {
            BasicSlotSetInsertAndLookup2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BasicSlotSetInsertAndLookup2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetIterateTest {
    pub base: Test,
}

impl BasicSlotSetIterateTest {
    pub unsafe fn test_body(this: *mut Self) {
        let set = BasicSlotSet::<8>::allocate(BUCKETS_TEST_PAGE);
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            if i % 7 == 0 {
                BasicSlotSet::<8>::insert::<{ BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 }>(set, i);
            }
            i += TEST_GRANULARITY;
        }
        BasicSlotSet::<8>::iterate::<
            BasicSlotSetIterateTestTestBodyClosure,
            { BasicSlotSetAccessMode::ATOMIC as u8 },
            { BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 },
        >(
            set,
            0,
            0,
            BUCKETS_TEST_PAGE,
            BasicSlotSetIterateTestTestBodyClosure { _empty: 0 },
            EmptyBucketMode::KEEP_EMPTY_BUCKETS,
        );
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            if i % 21 == 0 {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(BasicSlotSet::<8>::lookup(set, i)),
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
                                    __data: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size: 57,
                                    _of: std::marker::PhantomData,
                                },
                                74,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(i)".as_ptr(),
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
            } else {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(BasicSlotSet::<8>::lookup(set, i)),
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
                                    __data: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size: 57,
                                    _of: std::marker::PhantomData,
                                },
                                76,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(i)".as_ptr(),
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
            i += TEST_GRANULARITY;
        }
        BasicSlotSet::<8>::delete(set);
    }
}

pub static BASIC_SLOT_SET_ITERATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_basic_slot_set_iterate_test_test_info() {
    *BASIC_SLOT_SET_ITERATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBasicSlotSetIterateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BasicSlotSet".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Iterate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    52,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                52,
            ),
            UniquePtrBasicSlotSetIterateTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<BasicSlotSetIterateTest>>(TestFactoryImplVtable::<
                        BasicSlotSetIterateTest,
                    >::new_basic_slot_set_iterate_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetIterateTestTestBodyClosure {
    pub _empty: u8,
}

impl BasicSlotSetIterateTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: usize) -> SlotCallbackResult {
        if slot % 3 == 0 { SlotCallbackResult::KEEP_SLOT } else { SlotCallbackResult::REMOVE_SLOT }
    }
}

impl BasicSlotSetIterateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BASIC_SLOT_SET_ITERATE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetIterateTestVtable {
    pub destroy: unsafe fn(*mut BasicSlotSetIterateTest),
    pub delete: unsafe fn(*mut BasicSlotSetIterateTest),
    pub set_up: unsafe fn(*mut BasicSlotSetIterateTest),
    pub tear_down: unsafe fn(*mut BasicSlotSetIterateTest),
    pub test_body: unsafe fn(*mut BasicSlotSetIterateTest),
    pub setup: unsafe fn(*mut BasicSlotSetIterateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BASIC_SLOT_SET_ITERATE_TEST_VTABLE: rt::Const<(rt::VTable<BasicSlotSetIterateTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BasicSlotSetIterateTestVtable {
            destroy: BasicSlotSetIterateTest::destroy,
            delete: |p0| unsafe {
                BasicSlotSetIterateTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BasicSlotSetIterateTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl Call for BasicSlotSetIterateTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, slot: usize) -> SlotCallbackResult {
        BasicSlotSetIterateTestTestBodyClosure::call(this, slot)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetIterateFromHalfwayTest {
    pub base: Test,
}

impl BasicSlotSetIterateFromHalfwayTest {
    pub unsafe fn test_body(this: *mut Self) {
        let set = BasicSlotSet::<8>::allocate(BUCKETS_TEST_PAGE);
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            if i % 7 == 0 {
                BasicSlotSet::<8>::insert::<{ BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 }>(set, i);
            }
            i += TEST_GRANULARITY;
        }
        BasicSlotSet::<8>::iterate::<
            BasicSlotSetIterateFromHalfwayTestTestBodyClosure,
            { BasicSlotSetAccessMode::ATOMIC as u8 },
            { BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 },
        >(
            set,
            0,
            BUCKETS_TEST_PAGE / 2,
            BUCKETS_TEST_PAGE,
            BasicSlotSetIterateFromHalfwayTestTestBodyClosure { _empty: 0 },
            EmptyBucketMode::KEEP_EMPTY_BUCKETS,
        );
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            if i < TEST_PAGE_SIZE / 2 && i % 7 == 0 {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(BasicSlotSet::<8>::lookup(set, i)),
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
                                    __data: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size: 57,
                                    _of: std::marker::PhantomData,
                                },
                                105,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(i)".as_ptr(),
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
            } else if i >= TEST_PAGE_SIZE / 2 && i % 21 == 0 {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(BasicSlotSet::<8>::lookup(set, i)),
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
                                    __data: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size: 57,
                                    _of: std::marker::PhantomData,
                                },
                                107,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(i)".as_ptr(),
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
            } else {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(BasicSlotSet::<8>::lookup(set, i)),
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
                                    __data: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size: 57,
                                    _of: std::marker::PhantomData,
                                },
                                109,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(i)".as_ptr(),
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
            i += TEST_GRANULARITY;
        }
        BasicSlotSet::<8>::delete(set);
    }
}

pub static BASIC_SLOT_SET_ITERATE_FROM_HALFWAY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_basic_slot_set_iterate_from_halfway_test_test_info() {
    *BASIC_SLOT_SET_ITERATE_FROM_HALFWAY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBasicSlotSetIterateFromHalfwayTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BasicSlotSet".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IterateFromHalfway".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    83,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                83,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                83,
            ),
            UniquePtrBasicSlotSetIterateFromHalfwayTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BasicSlotSetIterateFromHalfwayTest>>(TestFactoryImplVtable::<BasicSlotSetIterateFromHalfwayTest>::new_basic_slot_set_iterate_from_halfway_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetIterateFromHalfwayTestTestBodyClosure {
    pub _empty: u8,
}

impl BasicSlotSetIterateFromHalfwayTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: usize) -> SlotCallbackResult {
        if slot % 3 == 0 { SlotCallbackResult::KEEP_SLOT } else { SlotCallbackResult::REMOVE_SLOT }
    }
}

impl BasicSlotSetIterateFromHalfwayTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BASIC_SLOT_SET_ITERATE_FROM_HALFWAY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetIterateFromHalfwayTestVtable {
    pub destroy: unsafe fn(*mut BasicSlotSetIterateFromHalfwayTest),
    pub delete: unsafe fn(*mut BasicSlotSetIterateFromHalfwayTest),
    pub set_up: unsafe fn(*mut BasicSlotSetIterateFromHalfwayTest),
    pub tear_down: unsafe fn(*mut BasicSlotSetIterateFromHalfwayTest),
    pub test_body: unsafe fn(*mut BasicSlotSetIterateFromHalfwayTest),
    pub setup: unsafe fn(*mut BasicSlotSetIterateFromHalfwayTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BASIC_SLOT_SET_ITERATE_FROM_HALFWAY_TEST_VTABLE: rt::Const<(
    rt::VTable<BasicSlotSetIterateFromHalfwayTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BasicSlotSetIterateFromHalfwayTestVtable {
        destroy: BasicSlotSetIterateFromHalfwayTest::destroy,
        delete: |p0| unsafe {
            BasicSlotSetIterateFromHalfwayTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BasicSlotSetIterateFromHalfwayTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for BasicSlotSetIterateFromHalfwayTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, slot: usize) -> SlotCallbackResult {
        BasicSlotSetIterateFromHalfwayTestTestBodyClosure::call(this, slot)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetRemoveTest {
    pub base: Test,
}

impl BasicSlotSetRemoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        let set = BasicSlotSet::<8>::allocate(BUCKETS_TEST_PAGE);
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            if i % 7 == 0 {
                BasicSlotSet::<8>::insert::<{ BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 }>(set, i);
            }
            i += TEST_GRANULARITY;
        }
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            if i % 3 != 0 {
                BasicSlotSet::<8>::remove(set, i);
            }
            i += TEST_GRANULARITY;
        }
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            if i % 21 == 0 {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(BasicSlotSet::<8>::lookup(set, i)),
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
                                    __data: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size: 57,
                                    _of: std::marker::PhantomData,
                                },
                                133,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(i)".as_ptr(),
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
            } else {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(BasicSlotSet::<8>::lookup(set, i)),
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
                                    __data: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size: 57,
                                    _of: std::marker::PhantomData,
                                },
                                135,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(i)".as_ptr(),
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
            i += TEST_GRANULARITY;
        }
        BasicSlotSet::<8>::delete(set);
    }
}

pub static BASIC_SLOT_SET_REMOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_basic_slot_set_remove_test_test_info() {
    *BASIC_SLOT_SET_REMOVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBasicSlotSetRemoveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BasicSlotSet".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Remove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    116,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                116,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                116,
            ),
            UniquePtrBasicSlotSetRemoveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BasicSlotSetRemoveTest>>(TestFactoryImplVtable::<
                    BasicSlotSetRemoveTest,
                >::new_basic_slot_set_remove_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BasicSlotSetRemoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BASIC_SLOT_SET_REMOVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetRemoveTestVtable {
    pub destroy: unsafe fn(*mut BasicSlotSetRemoveTest),
    pub delete: unsafe fn(*mut BasicSlotSetRemoveTest),
    pub set_up: unsafe fn(*mut BasicSlotSetRemoveTest),
    pub tear_down: unsafe fn(*mut BasicSlotSetRemoveTest),
    pub test_body: unsafe fn(*mut BasicSlotSetRemoveTest),
    pub setup: unsafe fn(*mut BasicSlotSetRemoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BASIC_SLOT_SET_REMOVE_TEST_VTABLE: rt::Const<(rt::VTable<BasicSlotSetRemoveTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BasicSlotSetRemoveTestVtable {
            destroy: BasicSlotSetRemoveTest::destroy,
            delete: |p0| unsafe {
                BasicSlotSetRemoveTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BasicSlotSetRemoveTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn check_remove_range_on(start: u32, end: u32) {
    let set = BasicSlotSet::<8>::allocate(BUCKETS_TEST_PAGE);
    let first = if start == 0 { 0usize } else { (start as usize).wrapping_sub(TEST_GRANULARITY) } as u32;
    let last = if end as usize == TEST_PAGE_SIZE { end as usize - TEST_GRANULARITY } else { end as usize } as u32;
    {
        let mut t = rt::room!([EmptyBucketMode; 2]);
        *(&raw mut t as *mut EmptyBucketMode) = EmptyBucketMode::FREE_EMPTY_BUCKETS;
        *(&raw mut t as *mut EmptyBucketMode).add(1) = EmptyBucketMode::KEEP_EMPTY_BUCKETS;
        let range = initializer_list::<EmptyBucketMode> { __begin: &raw mut t as *const EmptyBucketMode, __size: 2 };
        for mode in rt::values(range.begin(), range.end()) {
            let mut i = first;
            while i <= last {
                BasicSlotSet::<8>::insert::<{ BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 }>(set, i as usize);
                i = i.wrapping_add(TEST_GRANULARITY as u32);
            }
            BasicSlotSet::<8>::remove_range::<
                { BasicSlotSet::<8>::BITS_PER_BUCKET },
                { BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 },
            >(set, start as usize, end as usize, BUCKETS_TEST_PAGE, mode);
            if first != start {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(BasicSlotSet::<8>::lookup(
                                set,
                                first as usize
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_3, basic_string<i8>);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size: 57,
                                    _of: std::marker::PhantomData,
                                },
                                154,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_3.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(first)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_3.live()
                                }),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
            }
            if last == end {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(BasicSlotSet::<8>::lookup(set, last as usize)),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_3, basic_string<i8>);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size: 57,
                                    _of: std::marker::PhantomData,
                                },
                                157,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_3.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(last)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_3.live()
                                }),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
            }
            let mut i = start as usize;
            while i < end as usize {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(BasicSlotSet::<8>::lookup(set, i)),
                            expected_result: false
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_3, basic_string<i8>);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size: 57,
                                    _of: std::marker::PhantomData,
                                },
                                160,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_3.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(i)".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_3.live()
                                }),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                i += TEST_GRANULARITY;
            }
        }
    }
    BasicSlotSet::<8>::delete(set);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetRemoveRangeTest {
    pub base: Test,
}

impl BasicSlotSetRemoveRangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_remove_range_on(0, TEST_PAGE_SIZE as u32);
        check_remove_range_on((1 * TEST_GRANULARITY) as u32, (1023 * TEST_GRANULARITY) as u32);
        let mut start: u32 = 0;
        while start <= 32 {
            check_remove_range_on(
                start.wrapping_mul(TEST_GRANULARITY as u32),
                (start + 1).wrapping_mul(TEST_GRANULARITY as u32),
            );
            check_remove_range_on(
                start.wrapping_mul(TEST_GRANULARITY as u32),
                (start + 2).wrapping_mul(TEST_GRANULARITY as u32),
            );
            for i in 0..size_of::<[u32; 7]>() / size_of::<u32>() {
                let mut k: i32 = -3;
                while k <= 3 {
                    let end = (*(TEST_BODY_ENDS.p() as *const u32).add(i)).wrapping_add(k as u32);
                    if start < end {
                        check_remove_range_on(
                            start.wrapping_mul(TEST_GRANULARITY as u32),
                            end.wrapping_mul(TEST_GRANULARITY as u32),
                        );
                    }
                    k += 1;
                }
            }
            start += 1;
        }
        let set = BasicSlotSet::<8>::allocate(BUCKETS_TEST_PAGE);
        {
            let mut t = rt::room!([EmptyBucketMode; 2]);
            *(&raw mut t as *mut EmptyBucketMode) = EmptyBucketMode::FREE_EMPTY_BUCKETS;
            *(&raw mut t as *mut EmptyBucketMode).add(1) = EmptyBucketMode::KEEP_EMPTY_BUCKETS;
            let range =
                initializer_list::<EmptyBucketMode> { __begin: &raw mut t as *const EmptyBucketMode, __size: 2 };
            for mode in rt::values(range.begin(), range.end()) {
                BasicSlotSet::<8>::insert::<{ BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 }>(set, TEST_PAGE_SIZE / 2);
                BasicSlotSet::<8>::remove_range::<
                    { BasicSlotSet::<8>::BITS_PER_BUCKET },
                    { BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 },
                >(set, 0, TEST_PAGE_SIZE, BUCKETS_TEST_PAGE, mode);
                let mut i: u32 = 0;
                while (i as usize) < TEST_PAGE_SIZE {
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(BasicSlotSet::<8>::lookup(
                                    set, i as usize
                                )),
                                expected_result: false
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, basic_string<i8>);
                                rt::temp!(t_4, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_4.p(),
                                    TestPartResultType::NonFatalFailure,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                        __size: 57,
                                        _of: std::marker::PhantomData,
                                    },
                                    191,
                                    <basic_string<i8>>::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_3.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"set->Lookup(i)".as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_3.live()
                                    }),
                                );
                                AssertHelper::assign(t_4.live(), a);
                            }
                        }
                    }
                    i += TEST_GRANULARITY as u32;
                }
            }
        }
        BasicSlotSet::<8>::delete(set);
    }
}

pub static BASIC_SLOT_SET_REMOVE_RANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_basic_slot_set_remove_range_test_test_info() {
    *BASIC_SLOT_SET_REMOVE_RANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBasicSlotSetRemoveRangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BasicSlotSet".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RemoveRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    167,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                167,
            ),
            UniquePtrBasicSlotSetRemoveRangeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BasicSlotSetRemoveRangeTest>>(
                    TestFactoryImplVtable::<BasicSlotSetRemoveRangeTest>::new_basic_slot_set_remove_range_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_ENDS: rt::Const<[u32; 7]> = rt::Const::new([32, 64, 100, 128, 1024, 1500, 2048]);

impl BasicSlotSetRemoveRangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BASIC_SLOT_SET_REMOVE_RANGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetRemoveRangeTestVtable {
    pub destroy: unsafe fn(*mut BasicSlotSetRemoveRangeTest),
    pub delete: unsafe fn(*mut BasicSlotSetRemoveRangeTest),
    pub set_up: unsafe fn(*mut BasicSlotSetRemoveRangeTest),
    pub tear_down: unsafe fn(*mut BasicSlotSetRemoveRangeTest),
    pub test_body: unsafe fn(*mut BasicSlotSetRemoveRangeTest),
    pub setup: unsafe fn(*mut BasicSlotSetRemoveRangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BASIC_SLOT_SET_REMOVE_RANGE_TEST_VTABLE: rt::Const<(rt::VTable<BasicSlotSetRemoveRangeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BasicSlotSetRemoveRangeTestVtable {
            destroy: BasicSlotSetRemoveRangeTest::destroy,
            delete: |p0| unsafe {
                BasicSlotSetRemoveRangeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BasicSlotSetRemoveRangeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
