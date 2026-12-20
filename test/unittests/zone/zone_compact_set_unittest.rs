// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/zone/zone-compact-set-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::make_unique_T_712;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};
#[cfg(feature = "unittests")]
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1f5f_d1f5f, __Cr_unique_ptr_f759_cb7412613827f759, unique_ptr_2e8d, unique_ptr_2ebe,
    unique_ptr_50e4, unique_ptr_a03a, unique_ptr_a6e1, unique_ptr_b79a, unique_ptr_e024, unique_ptr_ef72,
    unique_ptr_eff3, unique_ptr_f702,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_ZoneCompactSetTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithZoneMixin};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleLike {
    pub ptr: *mut i32,
}

pub unsafe fn op_eq(lhs: HandleLike, rhs: HandleLike) -> bool { lhs.ptr == rhs.ptr }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTraits_HandleLike {
    pub _empty: u8,
}

impl ZoneCompactSetTraits_HandleLike {
    #[inline]
    pub unsafe fn HandleToPointer(handle: HandleLike) -> *mut i32 { handle.ptr }

    #[inline]
    pub unsafe fn PointerToHandle(ptr: *mut i32) -> HandleLike { HandleLike { ptr } }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_vtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTest),
    pub SetUp: unsafe fn(*mut ZoneCompactSetTest),
    pub TearDown: unsafe fn(*mut ZoneCompactSetTest),
    pub TestBody: unsafe fn(*mut ZoneCompactSetTest),
    pub Setup: unsafe fn(*mut ZoneCompactSetTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_VTABLE: rt::Const<(rt::VTable<ZoneCompactSetTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ZoneCompactSetTest_vtable {
            destroy: ZoneCompactSetTest::dtor,
            delete: |p0| unsafe {
                ZoneCompactSetTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const ZoneCompactSetTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }

    #[inline]
    pub unsafe fn NewHandleLike(this: *mut Self, value: i32) -> HandleLike {
        HandleLike {
            ptr: Zone::internal_New_T_102_41a51::<i32>(
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                value,
            ),
        }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_Empty_Test {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_Empty_Test_vtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTest_Empty_Test),
    pub delete: unsafe fn(*mut ZoneCompactSetTest_Empty_Test),
    pub SetUp: unsafe fn(*mut ZoneCompactSetTest_Empty_Test),
    pub TearDown: unsafe fn(*mut ZoneCompactSetTest_Empty_Test),
    pub TestBody: unsafe fn(*mut ZoneCompactSetTest_Empty_Test),
    pub Setup: unsafe fn(*mut ZoneCompactSetTest_Empty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_Empty_Test_VTABLE: rt::Const<(rt::VTable<ZoneCompactSetTest_Empty_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ZoneCompactSetTest_Empty_Test_vtable {
            destroy: ZoneCompactSetTest_Empty_Test::dtor,
            delete: |p0| unsafe {
                ZoneCompactSetTest_Empty_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ZoneCompactSetTest_Empty_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_Empty_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"0u".as_ptr(),
                &zone_compact_set.size::<i32>(),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.is_empty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        40,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.is_empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ZoneCompactSetTest::ctor(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZoneCompactSetTest_Empty_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_Empty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ZoneCompactSetTest_Empty_Test_test_info_() {
    *ZoneCompactSetTest_Empty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_50e4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ZoneCompactSetTest(),
            SuiteApiResolver::<ZoneCompactSetTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                36,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                36,
            ),
            unique_ptr_50e4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ZoneCompactSetTest_Empty_Test>>(TestFactoryImpl::<
                    ZoneCompactSetTest_Empty_Test,
                >::internal_new_14335(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_Empty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneCompactSetTest::dtor(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_SingleValue_Test {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_SingleValue_Test_vtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTest_SingleValue_Test),
    pub delete: unsafe fn(*mut ZoneCompactSetTest_SingleValue_Test),
    pub SetUp: unsafe fn(*mut ZoneCompactSetTest_SingleValue_Test),
    pub TearDown: unsafe fn(*mut ZoneCompactSetTest_SingleValue_Test),
    pub TestBody: unsafe fn(*mut ZoneCompactSetTest_SingleValue_Test),
    pub Setup: unsafe fn(*mut ZoneCompactSetTest_SingleValue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_SingleValue_Test_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTest_SingleValue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTest_SingleValue_Test_vtable {
        destroy: ZoneCompactSetTest_SingleValue_Test::dtor,
        delete: |p0| unsafe {
            ZoneCompactSetTest_SingleValue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ZoneCompactSetTest_SingleValue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_SingleValue_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let handle = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 5);
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"1u".as_ptr(),
                &zone_compact_set.size::<i32>(),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.is_empty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        50,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.is_empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_HandleLike_HandleLike(
                &raw mut gtest_ar,
                c"zone_compact_set.at(0)".as_ptr(),
                c"handle".as_ptr(),
                &zone_compact_set.internal_at_usize_const_ca4ee(0),
                &raw const handle,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.contains_HandleLike(handle)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        52,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ZoneCompactSetTest::ctor(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZoneCompactSetTest_SingleValue_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_SingleValue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ZoneCompactSetTest_SingleValue_Test_test_info_() {
    *ZoneCompactSetTest_SingleValue_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2e8d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ZoneCompactSetTest(),
            SuiteApiResolver::<ZoneCompactSetTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                43,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                43,
            ),
            unique_ptr_2e8d::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ZoneCompactSetTest_SingleValue_Test>>(TestFactoryImpl::<
                        ZoneCompactSetTest_SingleValue_Test,
                    >::internal_new_da619(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_SingleValue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneCompactSetTest::dtor(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_MultipleValue_Test {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_MultipleValue_Test_vtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTest_MultipleValue_Test),
    pub delete: unsafe fn(*mut ZoneCompactSetTest_MultipleValue_Test),
    pub SetUp: unsafe fn(*mut ZoneCompactSetTest_MultipleValue_Test),
    pub TearDown: unsafe fn(*mut ZoneCompactSetTest_MultipleValue_Test),
    pub TestBody: unsafe fn(*mut ZoneCompactSetTest_MultipleValue_Test),
    pub Setup: unsafe fn(*mut ZoneCompactSetTest_MultipleValue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_MultipleValue_Test_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTest_MultipleValue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTest_MultipleValue_Test_vtable {
        destroy: ZoneCompactSetTest_MultipleValue_Test::dtor,
        delete: |p0| unsafe {
            ZoneCompactSetTest_MultipleValue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ZoneCompactSetTest_MultipleValue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_MultipleValue_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let handle1 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 5);
        let handle2 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 8);
        let handle3 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 2);
        let handle4 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 1);
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle3,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle4,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"4u".as_ptr(),
                &zone_compact_set.size::<i32>(),
                &4,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.is_empty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        69,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.is_empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.contains_HandleLike(handle1)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        71,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.contains_HandleLike(handle2)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        72,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.contains_HandleLike(handle3)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        73,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle3)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.contains_HandleLike(handle4)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_23, basic_string<i8>);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        74,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_23.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle4)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_23.live()
                        }),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ZoneCompactSetTest::ctor(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZoneCompactSetTest_MultipleValue_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_MultipleValue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ZoneCompactSetTest_MultipleValue_Test_test_info_() {
    *ZoneCompactSetTest_MultipleValue_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eff3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MultipleValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ZoneCompactSetTest(),
            SuiteApiResolver::<ZoneCompactSetTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                55,
            ),
            unique_ptr_eff3::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ZoneCompactSetTest_MultipleValue_Test>>(TestFactoryImpl::<
                        ZoneCompactSetTest_MultipleValue_Test,
                    >::internal_new_136ff(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_MultipleValue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneCompactSetTest::dtor(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_DuplicateValue_Test {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_DuplicateValue_Test_vtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTest_DuplicateValue_Test),
    pub delete: unsafe fn(*mut ZoneCompactSetTest_DuplicateValue_Test),
    pub SetUp: unsafe fn(*mut ZoneCompactSetTest_DuplicateValue_Test),
    pub TearDown: unsafe fn(*mut ZoneCompactSetTest_DuplicateValue_Test),
    pub TestBody: unsafe fn(*mut ZoneCompactSetTest_DuplicateValue_Test),
    pub Setup: unsafe fn(*mut ZoneCompactSetTest_DuplicateValue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_DuplicateValue_Test_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTest_DuplicateValue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTest_DuplicateValue_Test_vtable {
        destroy: ZoneCompactSetTest_DuplicateValue_Test::dtor,
        delete: |p0| unsafe {
            ZoneCompactSetTest_DuplicateValue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ZoneCompactSetTest_DuplicateValue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_DuplicateValue_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let handle1 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 5);
        let handle2 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 8);
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"2u".as_ptr(),
                &zone_compact_set.size::<i32>(),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.is_empty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        89,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.is_empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.contains_HandleLike(handle1)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        91,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.contains_HandleLike(handle2)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        92,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ZoneCompactSetTest::ctor(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZoneCompactSetTest_DuplicateValue_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_DuplicateValue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ZoneCompactSetTest_DuplicateValue_Test_test_info_() {
    *ZoneCompactSetTest_DuplicateValue_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_e024);
            <basic_string<i8>>::ctor_0(t_1.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"DuplicateValue".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_ZoneCompactSetTest(),
                SuiteApiResolver::<ZoneCompactSetTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                    77,
                ),
                SuiteApiResolver::<ZoneCompactSetTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                    77,
                ),
                unique_ptr_e024::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ZoneCompactSetTest_DuplicateValue_Test>>(
                        TestFactoryImpl::<ZoneCompactSetTest_DuplicateValue_Test>::internal_new_71c55(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_DuplicateValue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneCompactSetTest::dtor(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_RemoveSingleValue_Test {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_RemoveSingleValue_Test_vtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTest_RemoveSingleValue_Test),
    pub delete: unsafe fn(*mut ZoneCompactSetTest_RemoveSingleValue_Test),
    pub SetUp: unsafe fn(*mut ZoneCompactSetTest_RemoveSingleValue_Test),
    pub TearDown: unsafe fn(*mut ZoneCompactSetTest_RemoveSingleValue_Test),
    pub TestBody: unsafe fn(*mut ZoneCompactSetTest_RemoveSingleValue_Test),
    pub Setup: unsafe fn(*mut ZoneCompactSetTest_RemoveSingleValue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_RemoveSingleValue_Test_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTest_RemoveSingleValue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTest_RemoveSingleValue_Test_vtable {
        destroy: ZoneCompactSetTest_RemoveSingleValue_Test::dtor,
        delete: |p0| unsafe {
            ZoneCompactSetTest_RemoveSingleValue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ZoneCompactSetTest_RemoveSingleValue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_RemoveSingleValue_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let handle1 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 5);
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"1u".as_ptr(),
                &zone_compact_set.size::<i32>(),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        ZoneCompactSet::<HandleLike>::remove_HandleLike(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"0u".as_ptr(),
                &zone_compact_set.size::<i32>(),
                &0,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.is_empty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        107,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.is_empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.contains_HandleLike(handle1)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        109,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ZoneCompactSetTest::ctor(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZoneCompactSetTest_RemoveSingleValue_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_RemoveSingleValue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ZoneCompactSetTest_RemoveSingleValue_Test_test_info_() {
    *ZoneCompactSetTest_RemoveSingleValue_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_a6e1);
            <basic_string<i8>>::ctor_0(t_1.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RemoveSingleValue".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_ZoneCompactSetTest(),
                SuiteApiResolver::<ZoneCompactSetTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                    95,
                ),
                SuiteApiResolver::<ZoneCompactSetTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                    95,
                ),
                unique_ptr_a6e1::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ZoneCompactSetTest_RemoveSingleValue_Test>>(
                        TestFactoryImpl::<ZoneCompactSetTest_RemoveSingleValue_Test>::internal_new_b3ce4(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_RemoveSingleValue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneCompactSetTest::dtor(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_RemoveFromMultipleValue_Test {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_RemoveFromMultipleValue_Test_vtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTest_RemoveFromMultipleValue_Test),
    pub delete: unsafe fn(*mut ZoneCompactSetTest_RemoveFromMultipleValue_Test),
    pub SetUp: unsafe fn(*mut ZoneCompactSetTest_RemoveFromMultipleValue_Test),
    pub TearDown: unsafe fn(*mut ZoneCompactSetTest_RemoveFromMultipleValue_Test),
    pub TestBody: unsafe fn(*mut ZoneCompactSetTest_RemoveFromMultipleValue_Test),
    pub Setup:
        unsafe fn(*mut ZoneCompactSetTest_RemoveFromMultipleValue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_RemoveFromMultipleValue_Test_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTest_RemoveFromMultipleValue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTest_RemoveFromMultipleValue_Test_vtable {
        destroy: ZoneCompactSetTest_RemoveFromMultipleValue_Test::dtor,
        delete: |p0| unsafe {
            ZoneCompactSetTest_RemoveFromMultipleValue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ZoneCompactSetTest_RemoveFromMultipleValue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_RemoveFromMultipleValue_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let handle1 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 5);
        let handle2 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 8);
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"2u".as_ptr(),
                &zone_compact_set.size::<i32>(),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        ZoneCompactSet::<HandleLike>::remove_HandleLike(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"1u".as_ptr(),
                &zone_compact_set.size::<i32>(),
                &1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.is_empty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        126,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.is_empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.contains_HandleLike(handle1)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        128,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.contains_HandleLike(handle2)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, basic_string<i8>);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        129,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ZoneCompactSetTest::ctor(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZoneCompactSetTest_RemoveFromMultipleValue_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_RemoveFromMultipleValue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ZoneCompactSetTest_RemoveFromMultipleValue_Test_test_info_() {
    *ZoneCompactSetTest_RemoveFromMultipleValue_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a03a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RemoveFromMultipleValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ZoneCompactSetTest(),
            SuiteApiResolver::<ZoneCompactSetTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                112,
            ),
            unique_ptr_a03a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ZoneCompactSetTest_RemoveFromMultipleValue_Test>>(
                    TestFactoryImpl::<ZoneCompactSetTest_RemoveFromMultipleValue_Test>::internal_new_6d461(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_RemoveFromMultipleValue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneCompactSetTest::dtor(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test_vtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test),
    pub delete: unsafe fn(*mut ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test),
    pub SetUp: unsafe fn(*mut ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test),
    pub TearDown: unsafe fn(*mut ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test),
    pub TestBody: unsafe fn(*mut ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test),
    pub Setup: unsafe fn(
        *mut ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test_vtable {
        destroy: ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test::dtor,
        delete: |p0| unsafe {
            ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let handle1 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 5);
        let handle2 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 8);
        let handle3 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 1);
        let handle4 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 2);
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle3,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle4,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"4u".as_ptr(),
                &zone_compact_set.size::<i32>(),
                &4,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        ZoneCompactSet::<HandleLike>::remove_HandleLike(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"3u".as_ptr(),
                &zone_compact_set.size::<i32>(),
                &3,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.is_empty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        150,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.is_empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.contains_HandleLike(handle1)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        152,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.contains_HandleLike(handle2)),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, basic_string<i8>);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        153,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.contains_HandleLike(handle3)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_22, basic_string<i8>);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        154,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_22.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle3)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_22.live()
                        }),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.contains_HandleLike(handle4)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_26, basic_string<i8>);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        155,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_26.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle4)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_26.live()
                        }),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ZoneCompactSetTest::ctor(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test_test_info_() {
    *ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f759_cb7412613827f759);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RemoveFromEvenMoreMultipleValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ZoneCompactSetTest(),
            SuiteApiResolver::<ZoneCompactSetTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                132,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                132,
            ),
            __Cr_unique_ptr_f759_cb7412613827f759::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test>>(
                    TestFactoryImpl::<ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test>::internal_new_5cec4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_RemoveFromEvenMoreMultipleValue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneCompactSetTest::dtor(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_RemoveNonExistent_Test {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_RemoveNonExistent_Test_vtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTest_RemoveNonExistent_Test),
    pub delete: unsafe fn(*mut ZoneCompactSetTest_RemoveNonExistent_Test),
    pub SetUp: unsafe fn(*mut ZoneCompactSetTest_RemoveNonExistent_Test),
    pub TearDown: unsafe fn(*mut ZoneCompactSetTest_RemoveNonExistent_Test),
    pub TestBody: unsafe fn(*mut ZoneCompactSetTest_RemoveNonExistent_Test),
    pub Setup: unsafe fn(*mut ZoneCompactSetTest_RemoveNonExistent_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_RemoveNonExistent_Test_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTest_RemoveNonExistent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTest_RemoveNonExistent_Test_vtable {
        destroy: ZoneCompactSetTest_RemoveNonExistent_Test::dtor,
        delete: |p0| unsafe {
            ZoneCompactSetTest_RemoveNonExistent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ZoneCompactSetTest_RemoveNonExistent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_RemoveNonExistent_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let handle1 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 5);
        let handle2 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 8);
        let handle3 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 1);
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::remove_HandleLike(
            &raw mut zone_compact_set,
            handle3,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"zone_compact_set.size()".as_ptr(),
                c"2u".as_ptr(),
                &zone_compact_set.size::<i32>(),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.is_empty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        171,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.is_empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.contains_HandleLike(handle1)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        173,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.contains_HandleLike(handle2)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        174,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.contains_HandleLike(handle3)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        175,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(handle3)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ZoneCompactSetTest::ctor(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZoneCompactSetTest_RemoveNonExistent_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_RemoveNonExistent_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ZoneCompactSetTest_RemoveNonExistent_Test_test_info_() {
    *ZoneCompactSetTest_RemoveNonExistent_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2ebe);
            <basic_string<i8>>::ctor_0(t_1.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RemoveNonExistent".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_ZoneCompactSetTest(),
                SuiteApiResolver::<ZoneCompactSetTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                    158,
                ),
                SuiteApiResolver::<ZoneCompactSetTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                    158,
                ),
                unique_ptr_2ebe::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ZoneCompactSetTest_RemoveNonExistent_Test>>(
                        TestFactoryImpl::<ZoneCompactSetTest_RemoveNonExistent_Test>::internal_new_7452e(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_RemoveNonExistent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneCompactSetTest::dtor(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_ContainsEmptySubset_Test {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_ContainsEmptySubset_Test_vtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTest_ContainsEmptySubset_Test),
    pub delete: unsafe fn(*mut ZoneCompactSetTest_ContainsEmptySubset_Test),
    pub SetUp: unsafe fn(*mut ZoneCompactSetTest_ContainsEmptySubset_Test),
    pub TearDown: unsafe fn(*mut ZoneCompactSetTest_ContainsEmptySubset_Test),
    pub TestBody: unsafe fn(*mut ZoneCompactSetTest_ContainsEmptySubset_Test),
    pub Setup: unsafe fn(*mut ZoneCompactSetTest_ContainsEmptySubset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_ContainsEmptySubset_Test_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTest_ContainsEmptySubset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTest_ContainsEmptySubset_Test_vtable {
        destroy: ZoneCompactSetTest_ContainsEmptySubset_Test::dtor,
        delete: |p0| unsafe {
            ZoneCompactSetTest_ContainsEmptySubset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ZoneCompactSetTest_ContainsEmptySubset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_ContainsEmptySubset_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let zone_compact_subset = ZoneCompactSet::<HandleLike>::new();
        let handle1 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 5);
        let handle2 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 8);
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.contains::<i32>(zone_compact_subset)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        188,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(zone_compact_subset)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_subset.contains::<i32>(zone_compact_set)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        189,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_subset.contains(zone_compact_set)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ZoneCompactSetTest::ctor(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZoneCompactSetTest_ContainsEmptySubset_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_ContainsEmptySubset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ZoneCompactSetTest_ContainsEmptySubset_Test_test_info_() {
    *ZoneCompactSetTest_ContainsEmptySubset_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f702);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ContainsEmptySubset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ZoneCompactSetTest(),
            SuiteApiResolver::<ZoneCompactSetTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                178,
            ),
            unique_ptr_f702::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ZoneCompactSetTest_ContainsEmptySubset_Test>>(
                    TestFactoryImpl::<ZoneCompactSetTest_ContainsEmptySubset_Test>::internal_new_4c16a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_ContainsEmptySubset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneCompactSetTest::dtor(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_ContainsSingleElementSubset_Test {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_ContainsSingleElementSubset_Test_vtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTest_ContainsSingleElementSubset_Test),
    pub delete: unsafe fn(*mut ZoneCompactSetTest_ContainsSingleElementSubset_Test),
    pub SetUp: unsafe fn(*mut ZoneCompactSetTest_ContainsSingleElementSubset_Test),
    pub TearDown: unsafe fn(*mut ZoneCompactSetTest_ContainsSingleElementSubset_Test),
    pub TestBody: unsafe fn(*mut ZoneCompactSetTest_ContainsSingleElementSubset_Test),
    pub Setup:
        unsafe fn(*mut ZoneCompactSetTest_ContainsSingleElementSubset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_ContainsSingleElementSubset_Test_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTest_ContainsSingleElementSubset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTest_ContainsSingleElementSubset_Test_vtable {
        destroy: ZoneCompactSetTest_ContainsSingleElementSubset_Test::dtor,
        delete: |p0| unsafe {
            ZoneCompactSetTest_ContainsSingleElementSubset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ZoneCompactSetTest_ContainsSingleElementSubset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_ContainsSingleElementSubset_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let mut zone_compact_subset = ZoneCompactSet::<HandleLike>::new();
        let handle1 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 5);
        let handle2 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 8);
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_subset,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.contains::<i32>(zone_compact_subset)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        204,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(zone_compact_subset)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_subset.contains::<i32>(zone_compact_set)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        205,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_subset.contains(zone_compact_set)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ZoneCompactSetTest::ctor(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZoneCompactSetTest_ContainsSingleElementSubset_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_ContainsSingleElementSubset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ZoneCompactSetTest_ContainsSingleElementSubset_Test_test_info_() {
    *ZoneCompactSetTest_ContainsSingleElementSubset_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1f5f_d1f5f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ContainsSingleElementSubset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ZoneCompactSetTest(),
            SuiteApiResolver::<ZoneCompactSetTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                192,
            ),
            __Cr_unique_ptr_1f5f_d1f5f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ZoneCompactSetTest_ContainsSingleElementSubset_Test>>(
                    TestFactoryImpl::<ZoneCompactSetTest_ContainsSingleElementSubset_Test>::internal_new_86d0a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_ContainsSingleElementSubset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneCompactSetTest::dtor(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_ContainsMultiElementSubset_Test {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_ContainsMultiElementSubset_Test_vtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTest_ContainsMultiElementSubset_Test),
    pub delete: unsafe fn(*mut ZoneCompactSetTest_ContainsMultiElementSubset_Test),
    pub SetUp: unsafe fn(*mut ZoneCompactSetTest_ContainsMultiElementSubset_Test),
    pub TearDown: unsafe fn(*mut ZoneCompactSetTest_ContainsMultiElementSubset_Test),
    pub TestBody: unsafe fn(*mut ZoneCompactSetTest_ContainsMultiElementSubset_Test),
    pub Setup:
        unsafe fn(*mut ZoneCompactSetTest_ContainsMultiElementSubset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_ContainsMultiElementSubset_Test_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTest_ContainsMultiElementSubset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTest_ContainsMultiElementSubset_Test_vtable {
        destroy: ZoneCompactSetTest_ContainsMultiElementSubset_Test::dtor,
        delete: |p0| unsafe {
            ZoneCompactSetTest_ContainsMultiElementSubset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ZoneCompactSetTest_ContainsMultiElementSubset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_ContainsMultiElementSubset_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let mut zone_compact_subset = ZoneCompactSet::<HandleLike>::new();
        let handle1 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 5);
        let handle2 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 8);
        let handle3 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 2);
        let handle4 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 1);
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle3,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle4,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_subset,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_subset,
            handle3,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.contains::<i32>(zone_compact_subset)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        225,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(zone_compact_subset)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_subset.contains::<i32>(zone_compact_set)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        226,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_subset.contains(zone_compact_set)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ZoneCompactSetTest::ctor(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZoneCompactSetTest_ContainsMultiElementSubset_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_ContainsMultiElementSubset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ZoneCompactSetTest_ContainsMultiElementSubset_Test_test_info_() {
    *ZoneCompactSetTest_ContainsMultiElementSubset_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b79a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ContainsMultiElementSubset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ZoneCompactSetTest(),
            SuiteApiResolver::<ZoneCompactSetTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                208,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                208,
            ),
            unique_ptr_b79a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ZoneCompactSetTest_ContainsMultiElementSubset_Test>>(
                    TestFactoryImpl::<ZoneCompactSetTest_ContainsMultiElementSubset_Test>::internal_new_58677(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_ContainsMultiElementSubset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneCompactSetTest::dtor(this as *mut ZoneCompactSetTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_DoesNotContainsNonSubset_Test {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest_DoesNotContainsNonSubset_Test_vtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTest_DoesNotContainsNonSubset_Test),
    pub delete: unsafe fn(*mut ZoneCompactSetTest_DoesNotContainsNonSubset_Test),
    pub SetUp: unsafe fn(*mut ZoneCompactSetTest_DoesNotContainsNonSubset_Test),
    pub TearDown: unsafe fn(*mut ZoneCompactSetTest_DoesNotContainsNonSubset_Test),
    pub TestBody: unsafe fn(*mut ZoneCompactSetTest_DoesNotContainsNonSubset_Test),
    pub Setup:
        unsafe fn(*mut ZoneCompactSetTest_DoesNotContainsNonSubset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_DoesNotContainsNonSubset_Test_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTest_DoesNotContainsNonSubset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneCompactSetTest_DoesNotContainsNonSubset_Test_vtable {
        destroy: ZoneCompactSetTest_DoesNotContainsNonSubset_Test::dtor,
        delete: |p0| unsafe {
            ZoneCompactSetTest_DoesNotContainsNonSubset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ZoneCompactSetTest_DoesNotContainsNonSubset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_DoesNotContainsNonSubset_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let mut zone_compact_other_set = ZoneCompactSet::<HandleLike>::new();
        let handle1 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 5);
        let handle2 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 8);
        let handle3 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 2);
        let handle4 = ZoneCompactSetTest::NewHandleLike(this as *mut ZoneCompactSetTest, 1);
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle1,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_set,
            handle3,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_other_set,
            handle2,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneCompactSet::<HandleLike>::insert_HandleLike(
            &raw mut zone_compact_other_set,
            handle4,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_set.contains::<i32>(zone_compact_other_set)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        245,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_set.contains(zone_compact_other_set)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(zone_compact_other_set.contains::<i32>(zone_compact_set)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        246,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"zone_compact_other_set.contains(zone_compact_set)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ZoneCompactSetTest::ctor(this as *mut ZoneCompactSetTest);
        *(this as *mut *const rt::Table) =
            &raw const ZoneCompactSetTest_DoesNotContainsNonSubset_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[cfg(feature = "unittests")]
pub static ZoneCompactSetTest_DoesNotContainsNonSubset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ZoneCompactSetTest_DoesNotContainsNonSubset_Test_test_info_() {
    *ZoneCompactSetTest_DoesNotContainsNonSubset_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ef72);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ZoneCompactSetTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DoesNotContainsNonSubset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ZoneCompactSetTest(),
            SuiteApiResolver::<ZoneCompactSetTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".as_ptr(),
                229,
            ),
            unique_ptr_ef72::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ZoneCompactSetTest_DoesNotContainsNonSubset_Test>>(
                    TestFactoryImpl::<ZoneCompactSetTest_DoesNotContainsNonSubset_Test>::internal_new_d7142(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest_DoesNotContainsNonSubset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneCompactSetTest::dtor(this as *mut ZoneCompactSetTest); }
}
