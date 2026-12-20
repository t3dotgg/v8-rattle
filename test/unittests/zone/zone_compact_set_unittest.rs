// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/zone/zone-compact-set-unittest.cc

use crate::lib::memory::{allocator, make_unique};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    UniquePtrZoneCompactSetTestContainsEmptySubsetTest, UniquePtrZoneCompactSetTestContainsMultiElementSubsetTest,
    UniquePtrZoneCompactSetTestContainsSingleElementSubsetTest,
    UniquePtrZoneCompactSetTestDoesNotContainsNonSubsetTest, UniquePtrZoneCompactSetTestDuplicateValueTest,
    UniquePtrZoneCompactSetTestEmptyTest, UniquePtrZoneCompactSetTestMultipleValueTest,
    UniquePtrZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest,
    UniquePtrZoneCompactSetTestRemoveFromMultipleValueTest, UniquePtrZoneCompactSetTestRemoveNonExistentTest,
    UniquePtrZoneCompactSetTestRemoveSingleValueTest, UniquePtrZoneCompactSetTestSingleValueTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_zone_compact_set_test;
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleLike {
    pub ptr: *mut i32,
}

pub unsafe fn eq(lhs: HandleLike, rhs: HandleLike) -> bool { lhs.ptr == rhs.ptr }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTraitsHandleLike {
    pub _empty: u8,
}

impl ZoneCompactSetTraitsHandleLike {
    #[inline]
    pub unsafe fn handle_to_pointer(handle: HandleLike) -> *mut i32 { handle.ptr }

    #[inline]
    pub unsafe fn pointer_to_handle(ptr: *mut i32) -> HandleLike { HandleLike { ptr } }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const ZONE_COMPACT_SET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }

    #[inline]
    pub unsafe fn new_handle_like(this: *mut Self, value: i32) -> HandleLike {
        HandleLike {
            ptr: Zone::make::<i32>(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
                value,
            ),
        }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_VTABLE: rt::Const<(rt::VTable<ZoneCompactSetTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ZoneCompactSetTestVtable {
            destroy: ZoneCompactSetTest::destroy,
            delete: |p0| unsafe {
                ZoneCompactSetTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestEmptyTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"0u".as_ptr(),
                &zone_compact_set.size(),
                &0,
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
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        39,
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
                    assertion_result: AssertionResult::from_bool(zone_compact_set.is_empty()),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        40,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.is_empty()".as_ptr(),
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

#[cfg(feature = "unittests")]
pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrZoneCompactSetTestEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    36,
                );
                t_2.live()
            },
            get_type_id_zone_compact_set_test(),
            SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                36,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                36,
            ),
            UniquePtrZoneCompactSetTestEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ZoneCompactSetTestEmptyTest>>(
                    TestFactoryImplVtable::<ZoneCompactSetTestEmptyTest>::new_zone_compact_set_test_empty_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ZoneCompactSetTest::construct(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZONE_COMPACT_SET_TEST_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneCompactSetTest::destroy(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestEmptyTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestEmptyTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestEmptyTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestEmptyTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestEmptyTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestEmptyTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<ZoneCompactSetTestEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ZoneCompactSetTestEmptyTestVtable {
            destroy: ZoneCompactSetTestEmptyTest::destroy,
            delete: |p0| unsafe {
                ZoneCompactSetTestEmptyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ZoneCompactSetTestEmptyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestSingleValueTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestSingleValueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let handle = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 5);
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"1u".as_ptr(),
                &zone_compact_set.size(),
                &1,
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
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        49,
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
                    assertion_result: AssertionResult::from_bool(zone_compact_set.is_empty()),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        50,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.is_empty()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_handle_like(
                &raw mut gtest_ar,
                c"zone_compact_set.at(0)".as_ptr(),
                c"handle".as_ptr(),
                &zone_compact_set.at(0),
                &raw const handle,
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
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        51,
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
                    assertion_result: AssertionResult::from_bool(zone_compact_set.contains_handle(handle)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        52,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle)".as_ptr(),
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

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_SINGLE_VALUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_single_value_test_test_info() {
    *ZONE_COMPACT_SET_TEST_SINGLE_VALUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrZoneCompactSetTestSingleValueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SingleValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    43,
                );
                t_2.live()
            },
            get_type_id_zone_compact_set_test(),
            SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                43,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                43,
            ),
            UniquePtrZoneCompactSetTestSingleValueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ZoneCompactSetTestSingleValueTest>>(TestFactoryImplVtable::<ZoneCompactSetTestSingleValueTest>::new_zone_compact_set_test_single_value_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestSingleValueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ZoneCompactSetTest::construct(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZONE_COMPACT_SET_TEST_SINGLE_VALUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneCompactSetTest::destroy(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestSingleValueTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestSingleValueTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestSingleValueTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestSingleValueTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestSingleValueTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestSingleValueTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestSingleValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_SINGLE_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestSingleValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTestSingleValueTestVtable {
        destroy: ZoneCompactSetTestSingleValueTest::destroy,
        delete: |p0| unsafe {
            ZoneCompactSetTestSingleValueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ZoneCompactSetTestSingleValueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestMultipleValueTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestMultipleValueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let handle1 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 5);
        let handle2 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 8);
        let handle3 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 2);
        let handle4 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 1);
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle3,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle4,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"4u".as_ptr(),
                &zone_compact_set.size(),
                &4,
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
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        68,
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
                    assertion_result: AssertionResult::from_bool(zone_compact_set.is_empty()),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        69,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.is_empty()".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_set.contains_handle(handle1)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        71,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle1)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_set.contains_handle(handle2)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        72,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle2)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_set.contains_handle(handle3)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        73,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle3)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_set.contains_handle(handle4)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        74,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle4)".as_ptr(),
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

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_MULTIPLE_VALUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_multiple_value_test_test_info() {
    *ZONE_COMPACT_SET_TEST_MULTIPLE_VALUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrZoneCompactSetTestMultipleValueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MultipleValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            get_type_id_zone_compact_set_test(),
            SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                55,
            ),
            UniquePtrZoneCompactSetTestMultipleValueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ZoneCompactSetTestMultipleValueTest>>(TestFactoryImplVtable::<ZoneCompactSetTestMultipleValueTest>::new_zone_compact_set_test_multiple_value_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestMultipleValueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ZoneCompactSetTest::construct(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZONE_COMPACT_SET_TEST_MULTIPLE_VALUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneCompactSetTest::destroy(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestMultipleValueTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestMultipleValueTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestMultipleValueTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestMultipleValueTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestMultipleValueTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestMultipleValueTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestMultipleValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_MULTIPLE_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestMultipleValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTestMultipleValueTestVtable {
        destroy: ZoneCompactSetTestMultipleValueTest::destroy,
        delete: |p0| unsafe {
            ZoneCompactSetTestMultipleValueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ZoneCompactSetTestMultipleValueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestDuplicateValueTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestDuplicateValueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let handle1 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 5);
        let handle2 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 8);
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"2u".as_ptr(),
                &zone_compact_set.size(),
                &2,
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
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        88,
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
                    assertion_result: AssertionResult::from_bool(zone_compact_set.is_empty()),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        89,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.is_empty()".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_set.contains_handle(handle1)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        91,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle1)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_set.contains_handle(handle2)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        92,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle2)".as_ptr(),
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

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_DUPLICATE_VALUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_duplicate_value_test_test_info() {
    *ZONE_COMPACT_SET_TEST_DUPLICATE_VALUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrZoneCompactSetTestDuplicateValueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DuplicateValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    77,
                );
                t_2.live()
            },
            get_type_id_zone_compact_set_test(),
            SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                77,
            ),
            UniquePtrZoneCompactSetTestDuplicateValueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ZoneCompactSetTestDuplicateValueTest>>(TestFactoryImplVtable::<ZoneCompactSetTestDuplicateValueTest>::new_zone_compact_set_test_duplicate_value_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestDuplicateValueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ZoneCompactSetTest::construct(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZONE_COMPACT_SET_TEST_DUPLICATE_VALUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneCompactSetTest::destroy(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestDuplicateValueTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestDuplicateValueTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestDuplicateValueTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestDuplicateValueTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestDuplicateValueTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestDuplicateValueTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestDuplicateValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_DUPLICATE_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestDuplicateValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTestDuplicateValueTestVtable {
        destroy: ZoneCompactSetTestDuplicateValueTest::destroy,
        delete: |p0| unsafe {
            ZoneCompactSetTestDuplicateValueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ZoneCompactSetTestDuplicateValueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestRemoveSingleValueTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestRemoveSingleValueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let handle1 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 5);
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"1u".as_ptr(),
                &zone_compact_set.size(),
                &1,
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
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        ZoneCompactSet::<HandleLike>::remove(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"0u".as_ptr(),
                &zone_compact_set.size(),
                &0,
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
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        106,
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
                    assertion_result: AssertionResult::from_bool(zone_compact_set.is_empty()),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        107,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.is_empty()".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_set.contains_handle(handle1)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        109,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle1)".as_ptr(),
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

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_REMOVE_SINGLE_VALUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_remove_single_value_test_test_info() {
    *ZONE_COMPACT_SET_TEST_REMOVE_SINGLE_VALUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrZoneCompactSetTestRemoveSingleValueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RemoveSingleValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    95,
                );
                t_2.live()
            },
            get_type_id_zone_compact_set_test(),
            SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                95,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                95,
            ),
            UniquePtrZoneCompactSetTestRemoveSingleValueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ZoneCompactSetTestRemoveSingleValueTest>>(TestFactoryImplVtable::<ZoneCompactSetTestRemoveSingleValueTest>::new_zone_compact_set_test_remove_single_value_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestRemoveSingleValueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ZoneCompactSetTest::construct(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZONE_COMPACT_SET_TEST_REMOVE_SINGLE_VALUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneCompactSetTest::destroy(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestRemoveSingleValueTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestRemoveSingleValueTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestRemoveSingleValueTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestRemoveSingleValueTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestRemoveSingleValueTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestRemoveSingleValueTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestRemoveSingleValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_REMOVE_SINGLE_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestRemoveSingleValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTestRemoveSingleValueTestVtable {
        destroy: ZoneCompactSetTestRemoveSingleValueTest::destroy,
        delete: |p0| unsafe {
            ZoneCompactSetTestRemoveSingleValueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ZoneCompactSetTestRemoveSingleValueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestRemoveFromMultipleValueTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestRemoveFromMultipleValueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let handle1 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 5);
        let handle2 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 8);
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"2u".as_ptr(),
                &zone_compact_set.size(),
                &2,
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
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        ZoneCompactSet::<HandleLike>::remove(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"1u".as_ptr(),
                &zone_compact_set.size(),
                &1,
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
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        125,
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
                    assertion_result: AssertionResult::from_bool(zone_compact_set.is_empty()),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        126,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.is_empty()".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_set.contains_handle(handle1)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        128,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle1)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_set.contains_handle(handle2)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        129,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle2)".as_ptr(),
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

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_REMOVE_FROM_MULTIPLE_VALUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_remove_from_multiple_value_test_test_info() {
    *ZONE_COMPACT_SET_TEST_REMOVE_FROM_MULTIPLE_VALUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrZoneCompactSetTestRemoveFromMultipleValueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RemoveFromMultipleValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    112,
                );
                t_2.live()
            },
            get_type_id_zone_compact_set_test(),
            SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                112,
            ),
            UniquePtrZoneCompactSetTestRemoveFromMultipleValueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ZoneCompactSetTestRemoveFromMultipleValueTest>>(TestFactoryImplVtable::<ZoneCompactSetTestRemoveFromMultipleValueTest>::new_zone_compact_set_test_remove_from_multiple_value_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestRemoveFromMultipleValueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ZoneCompactSetTest::construct(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZONE_COMPACT_SET_TEST_REMOVE_FROM_MULTIPLE_VALUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneCompactSetTest::destroy(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestRemoveFromMultipleValueTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestRemoveFromMultipleValueTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestRemoveFromMultipleValueTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestRemoveFromMultipleValueTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestRemoveFromMultipleValueTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestRemoveFromMultipleValueTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestRemoveFromMultipleValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_REMOVE_FROM_MULTIPLE_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestRemoveFromMultipleValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTestRemoveFromMultipleValueTestVtable {
        destroy: ZoneCompactSetTestRemoveFromMultipleValueTest::destroy,
        delete: |p0| unsafe {
            ZoneCompactSetTestRemoveFromMultipleValueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ZoneCompactSetTestRemoveFromMultipleValueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let handle1 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 5);
        let handle2 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 8);
        let handle3 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 1);
        let handle4 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 2);
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle3,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle4,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"4u".as_ptr(),
                &zone_compact_set.size(),
                &4,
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
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        ZoneCompactSet::<HandleLike>::remove(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"3u".as_ptr(),
                &zone_compact_set.size(),
                &3,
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
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        149,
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
                    assertion_result: AssertionResult::from_bool(zone_compact_set.is_empty()),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        150,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.is_empty()".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_set.contains_handle(handle1)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        152,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle1)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_set.contains_handle(handle2)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        153,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle2)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_set.contains_handle(handle3)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        154,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle3)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_set.contains_handle(handle4)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        155,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle4)".as_ptr(),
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

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_REMOVE_FROM_EVEN_MORE_MULTIPLE_VALUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_remove_from_even_more_multiple_value_test_test_info() {
    *ZONE_COMPACT_SET_TEST_REMOVE_FROM_EVEN_MORE_MULTIPLE_VALUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RemoveFromEvenMoreMultipleValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    132,
                );
                t_2.live()
            },
            get_type_id_zone_compact_set_test(),
            SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                132,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                132,
            ),
            UniquePtrZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest>>(TestFactoryImplVtable::<ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest>::new_zone_compact_set_test_remove_from_even_more_multiple_value_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ZoneCompactSetTest::construct(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZONE_COMPACT_SET_TEST_REMOVE_FROM_EVEN_MORE_MULTIPLE_VALUE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneCompactSetTest::destroy(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest),
    pub setup:
        unsafe fn(*mut ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_REMOVE_FROM_EVEN_MORE_MULTIPLE_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTestVtable {
        destroy: ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest::destroy,
        delete: |p0| unsafe {
            ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestRemoveNonExistentTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestRemoveNonExistentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let handle1 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 5);
        let handle2 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 8);
        let handle3 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 1);
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::remove(
            &raw mut zone_compact_set,
            handle3,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"2u".as_ptr(),
                &zone_compact_set.size(),
                &2,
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
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        170,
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
                    assertion_result: AssertionResult::from_bool(zone_compact_set.is_empty()),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        171,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.is_empty()".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_set.contains_handle(handle1)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        173,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle1)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_set.contains_handle(handle2)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        174,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle2)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_set.contains_handle(handle3)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        175,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle3)".as_ptr(),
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

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_REMOVE_NON_EXISTENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_remove_non_existent_test_test_info() {
    *ZONE_COMPACT_SET_TEST_REMOVE_NON_EXISTENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrZoneCompactSetTestRemoveNonExistentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RemoveNonExistent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            get_type_id_zone_compact_set_test(),
            SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrZoneCompactSetTestRemoveNonExistentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ZoneCompactSetTestRemoveNonExistentTest>>(TestFactoryImplVtable::<ZoneCompactSetTestRemoveNonExistentTest>::new_zone_compact_set_test_remove_non_existent_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestRemoveNonExistentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ZoneCompactSetTest::construct(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZONE_COMPACT_SET_TEST_REMOVE_NON_EXISTENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneCompactSetTest::destroy(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestRemoveNonExistentTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestRemoveNonExistentTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestRemoveNonExistentTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestRemoveNonExistentTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestRemoveNonExistentTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestRemoveNonExistentTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestRemoveNonExistentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_REMOVE_NON_EXISTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestRemoveNonExistentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTestRemoveNonExistentTestVtable {
        destroy: ZoneCompactSetTestRemoveNonExistentTest::destroy,
        delete: |p0| unsafe {
            ZoneCompactSetTestRemoveNonExistentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ZoneCompactSetTestRemoveNonExistentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestContainsEmptySubsetTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestContainsEmptySubsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let zone_compact_subset = ZoneCompactSet::<HandleLike>::new();
        let handle1 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 5);
        let handle2 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 8);
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_set.contains(zone_compact_subset)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        188,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(zone_compact_subset)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_subset.contains(zone_compact_set)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        189,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_subset.contains(zone_compact_set)".as_ptr(),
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

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_CONTAINS_EMPTY_SUBSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_contains_empty_subset_test_test_info() {
    *ZONE_COMPACT_SET_TEST_CONTAINS_EMPTY_SUBSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrZoneCompactSetTestContainsEmptySubsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ContainsEmptySubset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            get_type_id_zone_compact_set_test(),
            SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                178,
            ),
            UniquePtrZoneCompactSetTestContainsEmptySubsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ZoneCompactSetTestContainsEmptySubsetTest>>(TestFactoryImplVtable::<ZoneCompactSetTestContainsEmptySubsetTest>::new_zone_compact_set_test_contains_empty_subset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestContainsEmptySubsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ZoneCompactSetTest::construct(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZONE_COMPACT_SET_TEST_CONTAINS_EMPTY_SUBSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneCompactSetTest::destroy(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestContainsEmptySubsetTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestContainsEmptySubsetTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestContainsEmptySubsetTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestContainsEmptySubsetTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestContainsEmptySubsetTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestContainsEmptySubsetTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestContainsEmptySubsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_CONTAINS_EMPTY_SUBSET_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestContainsEmptySubsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTestContainsEmptySubsetTestVtable {
        destroy: ZoneCompactSetTestContainsEmptySubsetTest::destroy,
        delete: |p0| unsafe {
            ZoneCompactSetTestContainsEmptySubsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ZoneCompactSetTestContainsEmptySubsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestContainsSingleElementSubsetTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestContainsSingleElementSubsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let mut zone_compact_subset = ZoneCompactSet::<HandleLike>::new();
        let handle1 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 5);
        let handle2 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 8);
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_subset,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_set.contains(zone_compact_subset)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        204,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(zone_compact_subset)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_subset.contains(zone_compact_set)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        205,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_subset.contains(zone_compact_set)".as_ptr(),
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

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_CONTAINS_SINGLE_ELEMENT_SUBSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_contains_single_element_subset_test_test_info() {
    *ZONE_COMPACT_SET_TEST_CONTAINS_SINGLE_ELEMENT_SUBSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrZoneCompactSetTestContainsSingleElementSubsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ContainsSingleElementSubset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    192,
                );
                t_2.live()
            },
            get_type_id_zone_compact_set_test(),
            SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                192,
            ),
            UniquePtrZoneCompactSetTestContainsSingleElementSubsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ZoneCompactSetTestContainsSingleElementSubsetTest>>(TestFactoryImplVtable::<ZoneCompactSetTestContainsSingleElementSubsetTest>::new_zone_compact_set_test_contains_single_element_subset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestContainsSingleElementSubsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ZoneCompactSetTest::construct(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZONE_COMPACT_SET_TEST_CONTAINS_SINGLE_ELEMENT_SUBSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneCompactSetTest::destroy(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestContainsSingleElementSubsetTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestContainsSingleElementSubsetTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestContainsSingleElementSubsetTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestContainsSingleElementSubsetTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestContainsSingleElementSubsetTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestContainsSingleElementSubsetTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestContainsSingleElementSubsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_CONTAINS_SINGLE_ELEMENT_SUBSET_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestContainsSingleElementSubsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTestContainsSingleElementSubsetTestVtable {
        destroy: ZoneCompactSetTestContainsSingleElementSubsetTest::destroy,
        delete: |p0| unsafe {
            ZoneCompactSetTestContainsSingleElementSubsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ZoneCompactSetTestContainsSingleElementSubsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestContainsMultiElementSubsetTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestContainsMultiElementSubsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let mut zone_compact_subset = ZoneCompactSet::<HandleLike>::new();
        let handle1 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 5);
        let handle2 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 8);
        let handle3 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 2);
        let handle4 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 1);
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle3,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle4,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_subset,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_subset,
            handle3,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_set.contains(zone_compact_subset)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        225,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(zone_compact_subset)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_subset.contains(zone_compact_set)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        226,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_subset.contains(zone_compact_set)".as_ptr(),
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

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_CONTAINS_MULTI_ELEMENT_SUBSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_contains_multi_element_subset_test_test_info() {
    *ZONE_COMPACT_SET_TEST_CONTAINS_MULTI_ELEMENT_SUBSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrZoneCompactSetTestContainsMultiElementSubsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ContainsMultiElementSubset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    208,
                );
                t_2.live()
            },
            get_type_id_zone_compact_set_test(),
            SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                208,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                208,
            ),
            UniquePtrZoneCompactSetTestContainsMultiElementSubsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ZoneCompactSetTestContainsMultiElementSubsetTest>>(TestFactoryImplVtable::<ZoneCompactSetTestContainsMultiElementSubsetTest>::new_zone_compact_set_test_contains_multi_element_subset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestContainsMultiElementSubsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ZoneCompactSetTest::construct(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZONE_COMPACT_SET_TEST_CONTAINS_MULTI_ELEMENT_SUBSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneCompactSetTest::destroy(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestContainsMultiElementSubsetTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestContainsMultiElementSubsetTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestContainsMultiElementSubsetTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestContainsMultiElementSubsetTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestContainsMultiElementSubsetTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestContainsMultiElementSubsetTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestContainsMultiElementSubsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_CONTAINS_MULTI_ELEMENT_SUBSET_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestContainsMultiElementSubsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTestContainsMultiElementSubsetTestVtable {
        destroy: ZoneCompactSetTestContainsMultiElementSubsetTest::destroy,
        delete: |p0| unsafe {
            ZoneCompactSetTestContainsMultiElementSubsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ZoneCompactSetTestContainsMultiElementSubsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestDoesNotContainsNonSubsetTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestDoesNotContainsNonSubsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let mut zone_compact_other_set = ZoneCompactSet::<HandleLike>::new();
        let handle1 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 5);
        let handle2 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 8);
        let handle3 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 2);
        let handle4 = ZoneCompactSetTest::new_handle_like(this as *mut ZoneCompactSetTest, 1);
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_set,
            handle3,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_other_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert(
            &raw mut zone_compact_other_set,
            handle4,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_set.contains(zone_compact_other_set)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        245,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(zone_compact_other_set)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(zone_compact_other_set.contains(zone_compact_set)),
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
                            __data: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        246,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_other_set.contains(zone_compact_set)".as_ptr(),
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

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_DOES_NOT_CONTAINS_NON_SUBSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_does_not_contains_non_subset_test_test_info() {
    *ZONE_COMPACT_SET_TEST_DOES_NOT_CONTAINS_NON_SUBSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrZoneCompactSetTestDoesNotContainsNonSubsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DoesNotContainsNonSubset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    229,
                );
                t_2.live()
            },
            get_type_id_zone_compact_set_test(),
            SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                229,
            ),
            UniquePtrZoneCompactSetTestDoesNotContainsNonSubsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ZoneCompactSetTestDoesNotContainsNonSubsetTest>>(TestFactoryImplVtable::<ZoneCompactSetTestDoesNotContainsNonSubsetTest>::new_zone_compact_set_test_does_not_contains_non_subset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestDoesNotContainsNonSubsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ZoneCompactSetTest::construct(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZONE_COMPACT_SET_TEST_DOES_NOT_CONTAINS_NON_SUBSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneCompactSetTest::destroy(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestDoesNotContainsNonSubsetTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestDoesNotContainsNonSubsetTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestDoesNotContainsNonSubsetTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestDoesNotContainsNonSubsetTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestDoesNotContainsNonSubsetTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestDoesNotContainsNonSubsetTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestDoesNotContainsNonSubsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_DOES_NOT_CONTAINS_NON_SUBSET_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestDoesNotContainsNonSubsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTestDoesNotContainsNonSubsetTestVtable {
        destroy: ZoneCompactSetTestDoesNotContainsNonSubsetTest::destroy,
        delete: |p0| unsafe {
            ZoneCompactSetTestDoesNotContainsNonSubsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ZoneCompactSetTestDoesNotContainsNonSubsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
