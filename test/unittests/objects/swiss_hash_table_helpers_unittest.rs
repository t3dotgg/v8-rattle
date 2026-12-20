// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/swiss-hash-table-helpers-unittest.cc

use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{TupleI32I32I32_3, TupleI32I32I32_5, tuple, tuple_5};
use crate::lib::vector::VectorStringAllocator;
use crate::src::objects::swiss_hash_table_helpers::{
    BitMask, BitMaskUsize, DELETED, EMPTY, GroupPortableImpl, GroupSse2Impl, GroupSse2Polyfill, SENTINEL,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    elements_are, elements_are_i32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::generate_names;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreMatcher, ElementsAreMatcherI32, PredicateFormatterFromMatcher, PredicateFormatterFromMatcherI32,
    elements_are_2, elements_are_3, make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TypeParameterizedTest,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::TypesGroupSse2Polyfill;
use crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest<T> {
    pub base: Test,
    pub _of: std::marker::PhantomData<T>,
}

impl SwissTableGroupTest<GroupPortableImpl> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SWISS_TABLE_GROUP_TEST_GROUP_PORTABLE_IMPL_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl SwissTableGroupTest<GroupSse2Impl> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SWISS_TABLE_GROUP_TEST_GROUP_SSE2_IMPL_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl SwissTableGroupTest<GroupSse2Polyfill> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SWISS_TABLE_GROUP_TEST_GROUP_SSE2_POLYFILL_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_2<T> {
    pub destroy: unsafe fn(*mut SwissTableGroupTest<T>),
    pub delete: unsafe fn(*mut SwissTableGroupTest<T>),
    pub set_up: unsafe fn(*mut SwissTableGroupTest<T>),
    pub tear_down: unsafe fn(*mut SwissTableGroupTest<T>),
    pub test_body: unsafe fn(*mut SwissTableGroupTest<T>),
    pub setup: unsafe fn(*mut SwissTableGroupTest<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<T>,
}

pub static SWISS_TABLE_GROUP_TEST_GROUP_PORTABLE_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTest_2<GroupPortableImpl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTest_2::<GroupPortableImpl> {
        destroy: SwissTableGroupTest::<GroupPortableImpl>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTest::<GroupPortableImpl>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_GROUP_SSE2_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTest_2<GroupSse2Impl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTest_2::<GroupSse2Impl> {
        destroy: SwissTableGroupTest::<GroupSse2Impl>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTest::<GroupSse2Impl>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_GROUP_SSE2_POLYFILL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTest_2<GroupSse2Polyfill>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTest_2::<GroupSse2Polyfill> {
        destroy: SwissTableGroupTest::<GroupSse2Polyfill>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTest::<GroupSse2Polyfill>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

// Tests imported from Abseil's raw_hash_set_test.cc, modified to be
// parameterized.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_> {
    pub base: SwissTableGroupTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl SwissTableGroupTestEmptyGroupTest<GroupPortableImpl> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SwissTableGroupTest::<GroupPortableImpl>::construct(this as *mut SwissTableGroupTest<GroupPortableImpl>);
        (*this).base.base.vptr =
            &raw const SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_TEST_GROUP_PORTABLE_IMPL_VTABLE.0.0.slots as *const rt::Table;
        // Tests imported from Abseil's raw_hash_set_test.cc, modified to be
        // parameterized.
    }

    pub unsafe fn test_body(this: *mut Self) {
        let mut h: u8 = 0;
        while h != 128 {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_usize(
                            GroupPortableImpl::new(EMPTY_GROUP.p() as *const i8).match_(h)
                        ),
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
                                __data: c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                                __size: 65,
                                _of: std::marker::PhantomData,
                            },
                            36,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"TypeParam{kEmptyGroup}.Match(h)".as_ptr(),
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
            h = h.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SwissTableGroupTest::<GroupPortableImpl>::destroy(this as *mut SwissTableGroupTest<GroupPortableImpl>);
    }
}

impl SwissTableGroupTestEmptyGroupTest<GroupSse2Impl> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Impl>::construct(this as *mut SwissTableGroupTest<GroupSse2Impl>);
        (*this).base.base.vptr =
            &raw const SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_TEST_GROUP_SSE2_IMPL_VTABLE.0.0.slots as *const rt::Table;
        // Tests imported from Abseil's raw_hash_set_test.cc, modified to be
        // parameterized.
    }

    pub unsafe fn test_body(this: *mut Self) {
        let mut h: u8 = 0;
        while h != 128 {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_u32(
                            GroupSse2Impl::new(EMPTY_GROUP.p() as *const i8).match_(h)
                        ),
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
                                __data: c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                                __size: 65,
                                _of: std::marker::PhantomData,
                            },
                            36,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"TypeParam{kEmptyGroup}.Match(h)".as_ptr(),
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
            h = h.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Impl>::destroy(this as *mut SwissTableGroupTest<GroupSse2Impl>);
    }
}

impl SwissTableGroupTestEmptyGroupTest<GroupSse2Polyfill> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Polyfill>::construct(this as *mut SwissTableGroupTest<GroupSse2Polyfill>);
        (*this).base.base.vptr =
            &raw const SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_TEST_GROUP_SSE2_POLYFILL_VTABLE.0.0.slots as *const rt::Table;
        // Tests imported from Abseil's raw_hash_set_test.cc, modified to be
        // parameterized.
    }

    pub unsafe fn test_body(this: *mut Self) {
        let mut h: u8 = 0;
        while h != 128 {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_u32(
                            GroupSse2Polyfill::new(EMPTY_GROUP.p() as *const i8).match_(h)
                        ),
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
                                __data: c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                                __size: 65,
                                _of: std::marker::PhantomData,
                            },
                            36,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"TypeParam{kEmptyGroup}.Match(h)".as_ptr(),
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
            h = h.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Polyfill>::destroy(this as *mut SwissTableGroupTest<GroupSse2Polyfill>);
    }
}

pub static GTEST_SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_swiss_table_group_test_empty_group_registered() {
    *GTEST_SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesGroupSse2Polyfill>::register_str::<
            SwissTableGroupTestEmptyGroupTest<GroupSse2Impl>,
            SwissTableGroupTestEmptyGroupTest<GroupSse2Polyfill>,
            SwissTableGroupTestEmptyGroupTest<GroupPortableImpl>,
        >(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    31,
                );
                t_2.live()
            },
            c"SwissTableGroupTest".as_ptr(),
            c"EmptyGroup".as_ptr(),
            0,
            {
                generate_names(t_3.p());
                t_3.live()
            },
        )
    };
}

pub static EMPTY_GROUP: rt::Const<[i8; 16]> = rt::Const::new([
    SENTINEL, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTestEmptyGroupTest_2<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_>),
    pub setup:
        unsafe fn(*mut SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_TEST_GROUP_PORTABLE_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestEmptyGroupTest_2<GroupPortableImpl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTestEmptyGroupTest_2::<GroupPortableImpl> {
        destroy: SwissTableGroupTestEmptyGroupTest::<GroupPortableImpl>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTestEmptyGroupTest::<GroupPortableImpl>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissTableGroupTestEmptyGroupTest::<GroupPortableImpl>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_TEST_GROUP_SSE2_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestEmptyGroupTest_2<GroupSse2Impl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTestEmptyGroupTest_2::<GroupSse2Impl> {
        destroy: SwissTableGroupTestEmptyGroupTest::<GroupSse2Impl>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTestEmptyGroupTest::<GroupSse2Impl>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissTableGroupTestEmptyGroupTest::<GroupSse2Impl>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_TEST_GROUP_SSE2_POLYFILL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestEmptyGroupTest_2<GroupSse2Polyfill>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTestEmptyGroupTest_2::<GroupSse2Polyfill> {
        destroy: SwissTableGroupTestEmptyGroupTest::<GroupSse2Polyfill>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTestEmptyGroupTest::<GroupSse2Polyfill>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissTableGroupTestEmptyGroupTest::<GroupSse2Polyfill>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTestMatchTest<gtest_TypeParam_> {
    pub base: SwissTableGroupTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl SwissTableGroupTestMatchTest<GroupPortableImpl> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SwissTableGroupTest::<GroupPortableImpl>::construct(this as *mut SwissTableGroupTest<GroupPortableImpl>);
        (*this).base.base.vptr =
            &raw const SWISS_TABLE_GROUP_TEST_MATCH_TEST_GROUP_PORTABLE_IMPL_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        if GroupPortableImpl::WIDTH == 16 {
            let mut group: [i8; 16] = [EMPTY, 1, DELETED, 3, EMPTY, 5, SENTINEL, 7, 7, 5, 3, 1, 1, 1, 1, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_5>>::call::<
                    BitMaskUsize,
                    ElementsAreMatcher<tuple_5>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple_5>>(elements_are()),
                    c"TypeParam{group}.Match(0)".as_ptr(),
                    &GroupPortableImpl::new(&raw mut group as *const i8).match_(0),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            43,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32_3>>::call::<
                    BitMaskUsize,
                    ElementsAreMatcher<TupleI32I32I32_3>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleI32I32I32_3>>(elements_are_2::<
                        i32,
                    >(
                        1, 11, 12, 13, 14, 15,
                    )),
                    c"TypeParam{group}.Match(1)".as_ptr(),
                    &GroupPortableImpl::new(&raw mut group as *const i8).match_(1),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            44,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    BitMaskUsize,
                    ElementsAreMatcherI32,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(gmock_matchers::elements_are::<
                        i32,
                    >(3, 10)),
                    c"TypeParam{group}.Match(3)".as_ptr(),
                    &GroupPortableImpl::new(&raw mut group as *const i8).match_(3),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            45,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    BitMaskUsize,
                    ElementsAreMatcherI32,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(gmock_matchers::elements_are::<
                        i32,
                    >(5, 9)),
                    c"TypeParam{group}.Match(5)".as_ptr(),
                    &GroupPortableImpl::new(&raw mut group as *const i8).match_(5),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            46,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    BitMaskUsize,
                    ElementsAreMatcherI32,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(gmock_matchers::elements_are::<
                        i32,
                    >(7, 8)),
                    c"TypeParam{group}.Match(7)".as_ptr(),
                    &GroupPortableImpl::new(&raw mut group as *const i8).match_(7),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            47,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else if GroupPortableImpl::WIDTH == 8 {
            let mut group: [i8; 8] = [EMPTY, 1, 2, DELETED, 2, 1, SENTINEL, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_5>>::call::<
                    BitMaskUsize,
                    ElementsAreMatcher<tuple_5>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple_5>>(elements_are()),
                    c"TypeParam{group}.Match(0)".as_ptr(),
                    &GroupPortableImpl::new(&raw mut group as *const i8).match_(0),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            50,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32_5>>::call::<
                    BitMaskUsize,
                    ElementsAreMatcher<TupleI32I32I32_5>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleI32I32I32_5>>(elements_are_i32(
                        1, 5, 7,
                    )),
                    c"TypeParam{group}.Match(1)".as_ptr(),
                    &GroupPortableImpl::new(&raw mut group as *const i8).match_(1),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            51,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    BitMaskUsize,
                    ElementsAreMatcherI32,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(gmock_matchers::elements_are::<
                        i32,
                    >(2, 4)),
                    c"TypeParam{group}.Match(2)".as_ptr(),
                    &GroupPortableImpl::new(&raw mut group as *const i8).match_(2),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            52,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = Message::shl::<usize>(
                    Message::shl_i8_array::<30>(t.live(), rt::literal(b"No test coverage for kWidth==\0")),
                    GroupPortableImpl::WIDTH,
                ) as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::FatalFailure,
                    c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                    54,
                    c"Failed".as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SwissTableGroupTest::<GroupPortableImpl>::destroy(this as *mut SwissTableGroupTest<GroupPortableImpl>);
    }
}

impl SwissTableGroupTestMatchTest<GroupSse2Impl> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Impl>::construct(this as *mut SwissTableGroupTest<GroupSse2Impl>);
        (*this).base.base.vptr =
            &raw const SWISS_TABLE_GROUP_TEST_MATCH_TEST_GROUP_SSE2_IMPL_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        if GroupSse2Impl::WIDTH == 16 {
            let mut group: [i8; 16] = [EMPTY, 1, DELETED, 3, EMPTY, 5, SENTINEL, 7, 7, 5, 3, 1, 1, 1, 1, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_5>>::call::<
                    BitMask<u32, 16>,
                    ElementsAreMatcher<tuple_5>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple_5>>(elements_are()),
                    c"TypeParam{group}.Match(0)".as_ptr(),
                    &GroupSse2Impl::new(&raw mut group as *const i8).match_(0),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            43,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32_3>>::call::<
                    BitMask<u32, 16>,
                    ElementsAreMatcher<TupleI32I32I32_3>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleI32I32I32_3>>(elements_are_2::<
                        i32,
                    >(
                        1, 11, 12, 13, 14, 15,
                    )),
                    c"TypeParam{group}.Match(1)".as_ptr(),
                    &GroupSse2Impl::new(&raw mut group as *const i8).match_(1),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            44,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    BitMask<u32, 16>,
                    ElementsAreMatcherI32,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(gmock_matchers::elements_are::<
                        i32,
                    >(3, 10)),
                    c"TypeParam{group}.Match(3)".as_ptr(),
                    &GroupSse2Impl::new(&raw mut group as *const i8).match_(3),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            45,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    BitMask<u32, 16>,
                    ElementsAreMatcherI32,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(gmock_matchers::elements_are::<
                        i32,
                    >(5, 9)),
                    c"TypeParam{group}.Match(5)".as_ptr(),
                    &GroupSse2Impl::new(&raw mut group as *const i8).match_(5),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            46,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    BitMask<u32, 16>,
                    ElementsAreMatcherI32,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(gmock_matchers::elements_are::<
                        i32,
                    >(7, 8)),
                    c"TypeParam{group}.Match(7)".as_ptr(),
                    &GroupSse2Impl::new(&raw mut group as *const i8).match_(7),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            47,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else if GroupSse2Impl::WIDTH == 8 {
            let mut group: [i8; 8] = [EMPTY, 1, 2, DELETED, 2, 1, SENTINEL, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_5>>::call::<
                    BitMask<u32, 16>,
                    ElementsAreMatcher<tuple_5>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple_5>>(elements_are()),
                    c"TypeParam{group}.Match(0)".as_ptr(),
                    &GroupSse2Impl::new(&raw mut group as *const i8).match_(0),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            50,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32_5>>::call::<
                    BitMask<u32, 16>,
                    ElementsAreMatcher<TupleI32I32I32_5>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleI32I32I32_5>>(elements_are_i32(
                        1, 5, 7,
                    )),
                    c"TypeParam{group}.Match(1)".as_ptr(),
                    &GroupSse2Impl::new(&raw mut group as *const i8).match_(1),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            51,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    BitMask<u32, 16>,
                    ElementsAreMatcherI32,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(gmock_matchers::elements_are::<
                        i32,
                    >(2, 4)),
                    c"TypeParam{group}.Match(2)".as_ptr(),
                    &GroupSse2Impl::new(&raw mut group as *const i8).match_(2),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            52,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = Message::shl::<usize>(
                    Message::shl_i8_array::<30>(t.live(), rt::literal(b"No test coverage for kWidth==\0")),
                    GroupSse2Impl::WIDTH,
                ) as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::FatalFailure,
                    c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                    54,
                    c"Failed".as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Impl>::destroy(this as *mut SwissTableGroupTest<GroupSse2Impl>);
    }
}

impl SwissTableGroupTestMatchTest<GroupSse2Polyfill> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Polyfill>::construct(this as *mut SwissTableGroupTest<GroupSse2Polyfill>);
        (*this).base.base.vptr =
            &raw const SWISS_TABLE_GROUP_TEST_MATCH_TEST_GROUP_SSE2_POLYFILL_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        if GroupSse2Polyfill::WIDTH == 16 {
            let mut group: [i8; 16] = [EMPTY, 1, DELETED, 3, EMPTY, 5, SENTINEL, 7, 7, 5, 3, 1, 1, 1, 1, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_5>>::call::<
                    BitMask<u32, 16>,
                    ElementsAreMatcher<tuple_5>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple_5>>(elements_are()),
                    c"TypeParam{group}.Match(0)".as_ptr(),
                    &GroupSse2Polyfill::new(&raw mut group as *const i8).match_(0),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            43,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32_3>>::call::<
                    BitMask<u32, 16>,
                    ElementsAreMatcher<TupleI32I32I32_3>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleI32I32I32_3>>(elements_are_2::<
                        i32,
                    >(
                        1, 11, 12, 13, 14, 15,
                    )),
                    c"TypeParam{group}.Match(1)".as_ptr(),
                    &GroupSse2Polyfill::new(&raw mut group as *const i8).match_(1),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            44,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    BitMask<u32, 16>,
                    ElementsAreMatcherI32,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(gmock_matchers::elements_are::<
                        i32,
                    >(3, 10)),
                    c"TypeParam{group}.Match(3)".as_ptr(),
                    &GroupSse2Polyfill::new(&raw mut group as *const i8).match_(3),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            45,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    BitMask<u32, 16>,
                    ElementsAreMatcherI32,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(gmock_matchers::elements_are::<
                        i32,
                    >(5, 9)),
                    c"TypeParam{group}.Match(5)".as_ptr(),
                    &GroupSse2Polyfill::new(&raw mut group as *const i8).match_(5),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            46,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    BitMask<u32, 16>,
                    ElementsAreMatcherI32,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(gmock_matchers::elements_are::<
                        i32,
                    >(7, 8)),
                    c"TypeParam{group}.Match(7)".as_ptr(),
                    &GroupSse2Polyfill::new(&raw mut group as *const i8).match_(7),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            47,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else if GroupSse2Polyfill::WIDTH == 8 {
            let mut group: [i8; 8] = [EMPTY, 1, 2, DELETED, 2, 1, SENTINEL, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_5>>::call::<
                    BitMask<u32, 16>,
                    ElementsAreMatcher<tuple_5>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple_5>>(elements_are()),
                    c"TypeParam{group}.Match(0)".as_ptr(),
                    &GroupSse2Polyfill::new(&raw mut group as *const i8).match_(0),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            50,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32_5>>::call::<
                    BitMask<u32, 16>,
                    ElementsAreMatcher<TupleI32I32I32_5>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleI32I32I32_5>>(elements_are_i32(
                        1, 5, 7,
                    )),
                    c"TypeParam{group}.Match(1)".as_ptr(),
                    &GroupSse2Polyfill::new(&raw mut group as *const i8).match_(1),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            51,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    BitMask<u32, 16>,
                    ElementsAreMatcherI32,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(gmock_matchers::elements_are::<
                        i32,
                    >(2, 4)),
                    c"TypeParam{group}.Match(2)".as_ptr(),
                    &GroupSse2Polyfill::new(&raw mut group as *const i8).match_(2),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            52,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = Message::shl::<usize>(
                    Message::shl_i8_array::<30>(t.live(), rt::literal(b"No test coverage for kWidth==\0")),
                    GroupSse2Polyfill::WIDTH,
                ) as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::FatalFailure,
                    c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                    54,
                    c"Failed".as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Polyfill>::destroy(this as *mut SwissTableGroupTest<GroupSse2Polyfill>);
    }
}

pub static GTEST_SWISS_TABLE_GROUP_TEST_MATCH_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_swiss_table_group_test_match_registered() {
    *GTEST_SWISS_TABLE_GROUP_TEST_MATCH_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesGroupSse2Polyfill>::register_str::<
            SwissTableGroupTestMatchTest<GroupSse2Impl>,
            SwissTableGroupTestMatchTest<GroupSse2Polyfill>,
            SwissTableGroupTestMatchTest<GroupPortableImpl>,
        >(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    39,
                );
                t_2.live()
            },
            c"SwissTableGroupTest".as_ptr(),
            c"Match".as_ptr(),
            0,
            {
                generate_names(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTestMatchTest_2<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut SwissTableGroupTestMatchTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut SwissTableGroupTestMatchTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut SwissTableGroupTestMatchTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut SwissTableGroupTestMatchTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut SwissTableGroupTestMatchTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut SwissTableGroupTestMatchTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static SWISS_TABLE_GROUP_TEST_MATCH_TEST_GROUP_PORTABLE_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestMatchTest_2<GroupPortableImpl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTestMatchTest_2::<GroupPortableImpl> {
        destroy: SwissTableGroupTestMatchTest::<GroupPortableImpl>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTestMatchTest::<GroupPortableImpl>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissTableGroupTestMatchTest::<GroupPortableImpl>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_MATCH_TEST_GROUP_SSE2_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestMatchTest_2<GroupSse2Impl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTestMatchTest_2::<GroupSse2Impl> {
        destroy: SwissTableGroupTestMatchTest::<GroupSse2Impl>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTestMatchTest::<GroupSse2Impl>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissTableGroupTestMatchTest::<GroupSse2Impl>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_MATCH_TEST_GROUP_SSE2_POLYFILL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestMatchTest_2<GroupSse2Polyfill>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTestMatchTest_2::<GroupSse2Polyfill> {
        destroy: SwissTableGroupTestMatchTest::<GroupSse2Polyfill>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTestMatchTest::<GroupSse2Polyfill>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissTableGroupTestMatchTest::<GroupSse2Polyfill>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTestMatchEmptyTestVtable<gtest_TypeParam_> {
    pub base: SwissTableGroupTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl SwissTableGroupTestMatchEmptyTestVtable<GroupPortableImpl> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SwissTableGroupTest::<GroupPortableImpl>::construct(this as *mut SwissTableGroupTest<GroupPortableImpl>);
        (*this).base.base.vptr =
            &raw const SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_TEST_GROUP_PORTABLE_IMPL_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        if GroupPortableImpl::WIDTH == 16 {
            let mut group: [i8; 16] = [EMPTY, 1, DELETED, 3, EMPTY, 5, SENTINEL, 7, 7, 5, 3, 1, 1, 1, 1, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    BitMaskUsize,
                    ElementsAreMatcherI32,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(gmock_matchers::elements_are::<
                        i32,
                    >(0, 4)),
                    c"TypeParam{group}.MatchEmpty()".as_ptr(),
                    &GroupPortableImpl::new(&raw mut group as *const i8).match_empty(),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            62,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else if GroupPortableImpl::WIDTH == 8 {
            let mut group: [i8; 8] = [EMPTY, 1, 2, DELETED, 2, 1, SENTINEL, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcherI32::call::<BitMaskUsize, ElementsAreMatcher<tuple<i32>>, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<i32>>>(elements_are_3::<i32>(
                        0,
                    )),
                    c"TypeParam{group}.MatchEmpty()".as_ptr(),
                    &GroupPortableImpl::new(&raw mut group as *const i8).match_empty(),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            65,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = Message::shl::<usize>(
                    Message::shl_i8_array::<30>(t.live(), rt::literal(b"No test coverage for kWidth==\0")),
                    GroupPortableImpl::WIDTH,
                ) as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::FatalFailure,
                    c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                    67,
                    c"Failed".as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SwissTableGroupTest::<GroupPortableImpl>::destroy(this as *mut SwissTableGroupTest<GroupPortableImpl>);
    }
}

impl SwissTableGroupTestMatchEmptyTestVtable<GroupSse2Impl> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Impl>::construct(this as *mut SwissTableGroupTest<GroupSse2Impl>);
        (*this).base.base.vptr =
            &raw const SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_TEST_GROUP_SSE2_IMPL_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        if GroupSse2Impl::WIDTH == 16 {
            let mut group: [i8; 16] = [EMPTY, 1, DELETED, 3, EMPTY, 5, SENTINEL, 7, 7, 5, 3, 1, 1, 1, 1, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    BitMask<u32, 16>,
                    ElementsAreMatcherI32,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(gmock_matchers::elements_are::<
                        i32,
                    >(0, 4)),
                    c"TypeParam{group}.MatchEmpty()".as_ptr(),
                    &GroupSse2Impl::new(&raw mut group as *const i8).match_empty(),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            62,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else if GroupSse2Impl::WIDTH == 8 {
            let mut group: [i8; 8] = [EMPTY, 1, 2, DELETED, 2, 1, SENTINEL, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcherI32::call::<BitMask<u32, 16>, ElementsAreMatcher<tuple<i32>>, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<i32>>>(elements_are_3::<i32>(
                        0,
                    )),
                    c"TypeParam{group}.MatchEmpty()".as_ptr(),
                    &GroupSse2Impl::new(&raw mut group as *const i8).match_empty(),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            65,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = Message::shl::<usize>(
                    Message::shl_i8_array::<30>(t.live(), rt::literal(b"No test coverage for kWidth==\0")),
                    GroupSse2Impl::WIDTH,
                ) as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::FatalFailure,
                    c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                    67,
                    c"Failed".as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Impl>::destroy(this as *mut SwissTableGroupTest<GroupSse2Impl>);
    }
}

impl SwissTableGroupTestMatchEmptyTestVtable<GroupSse2Polyfill> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Polyfill>::construct(this as *mut SwissTableGroupTest<GroupSse2Polyfill>);
        (*this).base.base.vptr =
            &raw const SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_TEST_GROUP_SSE2_POLYFILL_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        if GroupSse2Polyfill::WIDTH == 16 {
            let mut group: [i8; 16] = [EMPTY, 1, DELETED, 3, EMPTY, 5, SENTINEL, 7, 7, 5, 3, 1, 1, 1, 1, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                    BitMask<u32, 16>,
                    ElementsAreMatcherI32,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(gmock_matchers::elements_are::<
                        i32,
                    >(0, 4)),
                    c"TypeParam{group}.MatchEmpty()".as_ptr(),
                    &GroupSse2Polyfill::new(&raw mut group as *const i8).match_empty(),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            62,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else if GroupSse2Polyfill::WIDTH == 8 {
            let mut group: [i8; 8] = [EMPTY, 1, 2, DELETED, 2, 1, SENTINEL, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcherI32::call::<BitMask<u32, 16>, ElementsAreMatcher<tuple<i32>>, 0, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<i32>>>(elements_are_3::<i32>(
                        0,
                    )),
                    c"TypeParam{group}.MatchEmpty()".as_ptr(),
                    &GroupSse2Polyfill::new(&raw mut group as *const i8).match_empty(),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            65,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = Message::shl::<usize>(
                    Message::shl_i8_array::<30>(t.live(), rt::literal(b"No test coverage for kWidth==\0")),
                    GroupSse2Polyfill::WIDTH,
                ) as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::FatalFailure,
                    c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                    67,
                    c"Failed".as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SwissTableGroupTest::<GroupSse2Polyfill>::destroy(this as *mut SwissTableGroupTest<GroupSse2Polyfill>);
    }
}

pub static GTEST_SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_swiss_table_group_test_match_empty_registered() {
    *GTEST_SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesGroupSse2Polyfill>::register_str::<
            SwissTableGroupTestMatchEmptyTestVtable<GroupSse2Impl>,
            SwissTableGroupTestMatchEmptyTestVtable<GroupSse2Polyfill>,
            SwissTableGroupTestMatchEmptyTestVtable<GroupPortableImpl>,
        >(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    58,
                );
                t_2.live()
            },
            c"SwissTableGroupTest".as_ptr(),
            c"MatchEmpty".as_ptr(),
            0,
            {
                generate_names(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTestMatchEmptyTestVtable_2<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut SwissTableGroupTestMatchEmptyTestVtable<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut SwissTableGroupTestMatchEmptyTestVtable<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut SwissTableGroupTestMatchEmptyTestVtable<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut SwissTableGroupTestMatchEmptyTestVtable<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut SwissTableGroupTestMatchEmptyTestVtable<gtest_TypeParam_>),
    pub setup:
        unsafe fn(*mut SwissTableGroupTestMatchEmptyTestVtable<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_TEST_GROUP_PORTABLE_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestMatchEmptyTestVtable_2<GroupPortableImpl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTestMatchEmptyTestVtable_2::<GroupPortableImpl> {
        destroy: SwissTableGroupTestMatchEmptyTestVtable::<GroupPortableImpl>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTestMatchEmptyTestVtable::<GroupPortableImpl>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissTableGroupTestMatchEmptyTestVtable::<GroupPortableImpl>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_TEST_GROUP_SSE2_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestMatchEmptyTestVtable_2<GroupSse2Impl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTestMatchEmptyTestVtable_2::<GroupSse2Impl> {
        destroy: SwissTableGroupTestMatchEmptyTestVtable::<GroupSse2Impl>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTestMatchEmptyTestVtable::<GroupSse2Impl>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissTableGroupTestMatchEmptyTestVtable::<GroupSse2Impl>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_TEST_GROUP_SSE2_POLYFILL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestMatchEmptyTestVtable_2<GroupSse2Polyfill>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTestMatchEmptyTestVtable_2::<GroupSse2Polyfill> {
        destroy: SwissTableGroupTestMatchEmptyTestVtable::<GroupSse2Polyfill>::destroy,
        delete: |p0| unsafe {
            SwissTableGroupTestMatchEmptyTestVtable::<GroupSse2Polyfill>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissTableGroupTestMatchEmptyTestVtable::<GroupSse2Polyfill>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));
