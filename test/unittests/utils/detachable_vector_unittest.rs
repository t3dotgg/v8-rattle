// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/utils/detachable-vector-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_255c_4255c, __Cr_unique_ptr_7c19_77c19, make_unique_T_712, unique_ptr_09d8, unique_ptr_5f22,
    unique_ptr_c693, unique_ptr_da19,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::utils::detachable_vector::{DetachableVector, DetachableVectorBase, DetachableVectorBase_kMinimumCapacity};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVector_ConstructIsEmpty_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVector_ConstructIsEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut DetachableVector_ConstructIsEmpty_Test),
    pub delete: unsafe fn(*mut DetachableVector_ConstructIsEmpty_Test),
    pub SetUp: unsafe fn(*mut DetachableVector_ConstructIsEmpty_Test),
    pub TearDown: unsafe fn(*mut DetachableVector_ConstructIsEmpty_Test),
    pub TestBody: unsafe fn(*mut DetachableVector_ConstructIsEmpty_Test),
    pub Setup: unsafe fn(*mut DetachableVector_ConstructIsEmpty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DetachableVector_ConstructIsEmpty_Test_VTABLE: rt::Const<(
    rt::VTable<DetachableVector_ConstructIsEmpty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DetachableVector_ConstructIsEmpty_Test_vtable {
        destroy: DetachableVector_ConstructIsEmpty_Test::dtor,
        delete: |p0| unsafe {
            DetachableVector_ConstructIsEmpty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DetachableVector_ConstructIsEmpty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DetachableVector_ConstructIsEmpty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DetachableVector_ConstructIsEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut v = DetachableVector::<i32>::new();
        let _v = rt::guard(&raw mut v);
        let empty_size: usize = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"empty_size".as_ptr(),
                c"v.size()".as_ptr(),
                &raw const empty_size,
                &DetachableVectorBase::size(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        16,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DetachableVectorBase::empty(&raw const v.base)),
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
                            __data_: c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        17,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.empty()".as_ptr(),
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
}

pub static DetachableVector_ConstructIsEmpty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DetachableVector_ConstructIsEmpty_Test_test_info_() {
    *DetachableVector_ConstructIsEmpty_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_09d8);
            <basic_string<i8>>::ctor_0(t_1.p(), c"DetachableVector".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ConstructIsEmpty".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                    12,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                    12,
                ),
                unique_ptr_09d8::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<DetachableVector_ConstructIsEmpty_Test>>(
                        TestFactoryImpl::<DetachableVector_ConstructIsEmpty_Test>::internal_new_f28d3(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl DetachableVector_ConstructIsEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVector_PushAddsElement_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVector_PushAddsElement_Test_vtable {
    pub destroy: unsafe fn(*mut DetachableVector_PushAddsElement_Test),
    pub delete: unsafe fn(*mut DetachableVector_PushAddsElement_Test),
    pub SetUp: unsafe fn(*mut DetachableVector_PushAddsElement_Test),
    pub TearDown: unsafe fn(*mut DetachableVector_PushAddsElement_Test),
    pub TestBody: unsafe fn(*mut DetachableVector_PushAddsElement_Test),
    pub Setup: unsafe fn(*mut DetachableVector_PushAddsElement_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DetachableVector_PushAddsElement_Test_VTABLE: rt::Const<(
    rt::VTable<DetachableVector_PushAddsElement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DetachableVector_PushAddsElement_Test_vtable {
        destroy: DetachableVector_PushAddsElement_Test::dtor,
        delete: |p0| unsafe {
            DetachableVector_PushAddsElement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DetachableVector_PushAddsElement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DetachableVector_PushAddsElement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DetachableVector_PushAddsElement_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut v = DetachableVector::<i32>::new();
        let _v = rt::guard(&raw mut v);
        DetachableVector::<i32>::internal_push_back_T_90881(&raw mut v, &1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"v.front()".as_ptr(),
                &1,
                DetachableVector::<i32>::front(&raw const v),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"v.back()".as_ptr(),
                &1,
                DetachableVector::<i32>::back(&raw const v),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        26,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"v.at(0)".as_ptr(),
                &1,
                DetachableVector::<i32>::at(&raw const v, 0),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        let one_size: usize = 1;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"one_size".as_ptr(),
                c"v.size()".as_ptr(),
                &raw const one_size,
                &DetachableVectorBase::size(&raw const v.base),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DetachableVectorBase::empty(&raw const v.base)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        30,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static DetachableVector_PushAddsElement_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DetachableVector_PushAddsElement_Test_test_info_() {
    *DetachableVector_PushAddsElement_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_da19);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DetachableVector".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PushAddsElement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                20,
            ),
            unique_ptr_da19::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<DetachableVector_PushAddsElement_Test>>(TestFactoryImpl::<
                        DetachableVector_PushAddsElement_Test,
                    >::internal_new_68341(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DetachableVector_PushAddsElement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVector_AfterFreeIsEmpty_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVector_AfterFreeIsEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut DetachableVector_AfterFreeIsEmpty_Test),
    pub delete: unsafe fn(*mut DetachableVector_AfterFreeIsEmpty_Test),
    pub SetUp: unsafe fn(*mut DetachableVector_AfterFreeIsEmpty_Test),
    pub TearDown: unsafe fn(*mut DetachableVector_AfterFreeIsEmpty_Test),
    pub TestBody: unsafe fn(*mut DetachableVector_AfterFreeIsEmpty_Test),
    pub Setup: unsafe fn(*mut DetachableVector_AfterFreeIsEmpty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DetachableVector_AfterFreeIsEmpty_Test_VTABLE: rt::Const<(
    rt::VTable<DetachableVector_AfterFreeIsEmpty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DetachableVector_AfterFreeIsEmpty_Test_vtable {
        destroy: DetachableVector_AfterFreeIsEmpty_Test::dtor,
        delete: |p0| unsafe {
            DetachableVector_AfterFreeIsEmpty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DetachableVector_AfterFreeIsEmpty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DetachableVector_AfterFreeIsEmpty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DetachableVector_AfterFreeIsEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut v = DetachableVector::<i32>::new();
        let _v = rt::guard(&raw mut v);
        DetachableVector::<i32>::internal_push_back_T_90881(&raw mut v, &1);
        DetachableVector::<i32>::free(&raw mut v);
        let empty_size: usize = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"empty_size".as_ptr(),
                c"v.size()".as_ptr(),
                &raw const empty_size,
                &DetachableVectorBase::size(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DetachableVectorBase::empty(&raw const v.base)),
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
                            __data_: c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        41,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.empty()".as_ptr(),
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
}

pub static DetachableVector_AfterFreeIsEmpty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DetachableVector_AfterFreeIsEmpty_Test_test_info_() {
    *DetachableVector_AfterFreeIsEmpty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7c19_77c19);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DetachableVector".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AfterFreeIsEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                33,
            ),
            __Cr_unique_ptr_7c19_77c19::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DetachableVector_AfterFreeIsEmpty_Test>>(
                    TestFactoryImpl::<DetachableVector_AfterFreeIsEmpty_Test>::internal_new_e95eabc55649c63d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DetachableVector_AfterFreeIsEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

/// This test relies on ASAN to detect leaks and double-frees.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVector_DetachLeaksBackingStore_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVector_DetachLeaksBackingStore_Test_vtable {
    pub destroy: unsafe fn(*mut DetachableVector_DetachLeaksBackingStore_Test),
    pub delete: unsafe fn(*mut DetachableVector_DetachLeaksBackingStore_Test),
    pub SetUp: unsafe fn(*mut DetachableVector_DetachLeaksBackingStore_Test),
    pub TearDown: unsafe fn(*mut DetachableVector_DetachLeaksBackingStore_Test),
    pub TestBody: unsafe fn(*mut DetachableVector_DetachLeaksBackingStore_Test),
    pub Setup: unsafe fn(*mut DetachableVector_DetachLeaksBackingStore_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DetachableVector_DetachLeaksBackingStore_Test_VTABLE: rt::Const<(
    rt::VTable<DetachableVector_DetachLeaksBackingStore_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DetachableVector_DetachLeaksBackingStore_Test_vtable {
        destroy: DetachableVector_DetachLeaksBackingStore_Test::dtor,
        delete: |p0| unsafe {
            DetachableVector_DetachLeaksBackingStore_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DetachableVector_DetachLeaksBackingStore_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DetachableVector_DetachLeaksBackingStore_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const DetachableVector_DetachLeaksBackingStore_Test_VTABLE.0.0.slots as *const rt::Table;
        // This test relies on ASAN to detect leaks and double-frees.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut v = DetachableVector::<i32>::new();
        let _v = rt::guard(&raw mut v);
        let mut v2 = DetachableVector::<i32>::new();
        let _v2 = rt::guard(&raw mut v2);
        let one_size: usize = 1;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DetachableVectorBase::empty(&raw const v2.base)),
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
                            __data_: c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        50,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v2.empty()".as_ptr(),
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
        // Force allocation of the backing store.
        DetachableVector::<i32>::internal_push_back_T_90881(&raw mut v, &1);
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
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"one_size".as_ptr(),
                c"v2.size()".as_ptr(),
                &raw const one_size,
                &DetachableVectorBase::size(&raw const v2.base),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DetachableVectorBase::empty(&raw const v.base)),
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
                            __data_: c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        61,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.empty()".as_ptr(),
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
        // The destructor of v2 will release the backing store.
    }
}

pub static DetachableVector_DetachLeaksBackingStore_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DetachableVector_DetachLeaksBackingStore_Test_test_info_() {
    *DetachableVector_DetachLeaksBackingStore_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c693);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DetachableVector".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DetachLeaksBackingStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                45,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                45,
            ),
            unique_ptr_c693::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DetachableVector_DetachLeaksBackingStore_Test>>(
                    TestFactoryImpl::<DetachableVector_DetachLeaksBackingStore_Test>::internal_new_b013f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DetachableVector_DetachLeaksBackingStore_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVector_PushAndPopWithReallocation_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVector_PushAndPopWithReallocation_Test_vtable {
    pub destroy: unsafe fn(*mut DetachableVector_PushAndPopWithReallocation_Test),
    pub delete: unsafe fn(*mut DetachableVector_PushAndPopWithReallocation_Test),
    pub SetUp: unsafe fn(*mut DetachableVector_PushAndPopWithReallocation_Test),
    pub TearDown: unsafe fn(*mut DetachableVector_PushAndPopWithReallocation_Test),
    pub TestBody: unsafe fn(*mut DetachableVector_PushAndPopWithReallocation_Test),
    pub Setup:
        unsafe fn(*mut DetachableVector_PushAndPopWithReallocation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DetachableVector_PushAndPopWithReallocation_Test_VTABLE: rt::Const<(
    rt::VTable<DetachableVector_PushAndPopWithReallocation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DetachableVector_PushAndPopWithReallocation_Test_vtable {
        destroy: DetachableVector_PushAndPopWithReallocation_Test::dtor,
        delete: |p0| unsafe {
            DetachableVector_PushAndPopWithReallocation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DetachableVector_PushAndPopWithReallocation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DetachableVector_PushAndPopWithReallocation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const DetachableVector_PushAndPopWithReallocation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut v = DetachableVector::<usize>::new();
        let _v = rt::guard(&raw mut v);
        let kMinimumCapacity = *DetachableVectorBase_kMinimumCapacity.p();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"v.capacity()".as_ptr(),
                &0,
                &DetachableVectorBase::capacity(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"v.size()".as_ptr(),
                &0,
                &DetachableVectorBase::size(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        DetachableVector::<usize>::internal_push_back_T_90881(&raw mut v, &0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kMinimumCapacity".as_ptr(),
                c"v.capacity()".as_ptr(),
                &raw const kMinimumCapacity,
                &DetachableVectorBase::capacity(&raw const v.base),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"v.size()".as_ptr(),
                &1,
                &DetachableVectorBase::size(&raw const v.base),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // Push values until the reallocation happens.
        let mut i: usize = 1;
        while i <= kMinimumCapacity {
            DetachableVector::<usize>::internal_push_back_T_90881(&raw mut v, &raw const i);
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"2 * kMinimumCapacity".as_ptr(),
                c"v.capacity()".as_ptr(),
                &2usize.wrapping_mul(kMinimumCapacity),
                &DetachableVectorBase::capacity(&raw const v.base),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kMinimumCapacity + 1".as_ptr(),
                c"v.size()".as_ptr(),
                &kMinimumCapacity.wrapping_add(1),
                &DetachableVectorBase::size(&raw const v.base),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kMinimumCapacity".as_ptr(),
                c"v.back()".as_ptr(),
                &raw const kMinimumCapacity,
                DetachableVector::<usize>::back(&raw const v),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        DetachableVectorBase::pop_back(&raw mut v.base);
        DetachableVector::<usize>::internal_push_back_T_90881(&raw mut v, &100);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"100u".as_ptr(),
                c"v.back()".as_ptr(),
                &100,
                DetachableVector::<usize>::back(&raw const v),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        DetachableVectorBase::pop_back(&raw mut v.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kMinimumCapacity - 1".as_ptr(),
                c"v.back()".as_ptr(),
                &kMinimumCapacity.wrapping_sub(1),
                DetachableVector::<usize>::back(&raw const v),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
    }
}

pub static DetachableVector_PushAndPopWithReallocation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DetachableVector_PushAndPopWithReallocation_Test_test_info_() {
    *DetachableVector_PushAndPopWithReallocation_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_255c_4255c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DetachableVector".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PushAndPopWithReallocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                66,
            ),
            __Cr_unique_ptr_255c_4255c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DetachableVector_PushAndPopWithReallocation_Test>>(
                    TestFactoryImpl::<DetachableVector_PushAndPopWithReallocation_Test>::internal_new_498e5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DetachableVector_PushAndPopWithReallocation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVector_ShrinkToFit_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVector_ShrinkToFit_Test_vtable {
    pub destroy: unsafe fn(*mut DetachableVector_ShrinkToFit_Test),
    pub delete: unsafe fn(*mut DetachableVector_ShrinkToFit_Test),
    pub SetUp: unsafe fn(*mut DetachableVector_ShrinkToFit_Test),
    pub TearDown: unsafe fn(*mut DetachableVector_ShrinkToFit_Test),
    pub TestBody: unsafe fn(*mut DetachableVector_ShrinkToFit_Test),
    pub Setup: unsafe fn(*mut DetachableVector_ShrinkToFit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DetachableVector_ShrinkToFit_Test_VTABLE: rt::Const<
    (rt::VTable<DetachableVector_ShrinkToFit_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DetachableVector_ShrinkToFit_Test_vtable {
        destroy: DetachableVector_ShrinkToFit_Test::dtor,
        delete: |p0| unsafe {
            DetachableVector_ShrinkToFit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DetachableVector_ShrinkToFit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DetachableVector_ShrinkToFit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DetachableVector_ShrinkToFit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut v = DetachableVector::<usize>::new();
        let _v = rt::guard(&raw mut v);
        let kMinimumCapacity = *DetachableVectorBase_kMinimumCapacity.p();
        // shrink_to_fit doesn't affect the empty capacity DetachableVector.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"v.capacity()".as_ptr(),
                &0,
                &DetachableVectorBase::capacity(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        DetachableVector::<usize>::internal_shrink_to_fit_08752(&raw mut v);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"v.capacity()".as_ptr(),
                &0,
                &DetachableVectorBase::capacity(&raw const v.base),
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
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Do not shrink the buffer if it's smaller than kMinimumCapacity.
        DetachableVector::<usize>::internal_push_back_T_90881(&raw mut v, &0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kMinimumCapacity".as_ptr(),
                c"v.capacity()".as_ptr(),
                &raw const kMinimumCapacity,
                &DetachableVectorBase::capacity(&raw const v.base),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        DetachableVector::<usize>::internal_shrink_to_fit_08752(&raw mut v);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kMinimumCapacity".as_ptr(),
                c"v.capacity()".as_ptr(),
                &raw const kMinimumCapacity,
                &DetachableVectorBase::capacity(&raw const v.base),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // Fill items to |v| until the buffer grows twice.
        let mut i: usize = 0;
        while i < 2usize.wrapping_mul(kMinimumCapacity) {
            DetachableVector::<usize>::internal_push_back_T_90881(&raw mut v, &raw const i);
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"2 * kMinimumCapacity + 1".as_ptr(),
                c"v.size()".as_ptr(),
                &2usize.wrapping_mul(kMinimumCapacity).wrapping_add(1),
                &DetachableVectorBase::size(&raw const v.base),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"4 * kMinimumCapacity".as_ptr(),
                c"v.capacity()".as_ptr(),
                &4usize.wrapping_mul(kMinimumCapacity),
                &DetachableVectorBase::capacity(&raw const v.base),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        // Do not shrink the buffer if the number of unused slots is not large enough.
        DetachableVector::<usize>::internal_shrink_to_fit_08752(&raw mut v);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"2 * kMinimumCapacity + 1".as_ptr(),
                c"v.size()".as_ptr(),
                &2usize.wrapping_mul(kMinimumCapacity).wrapping_add(1),
                &DetachableVectorBase::size(&raw const v.base),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"4 * kMinimumCapacity".as_ptr(),
                c"v.capacity()".as_ptr(),
                &4usize.wrapping_mul(kMinimumCapacity),
                &DetachableVectorBase::capacity(&raw const v.base),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        DetachableVectorBase::pop_back(&raw mut v.base);
        DetachableVectorBase::pop_back(&raw mut v.base);
        DetachableVector::<usize>::internal_shrink_to_fit_08752(&raw mut v);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"2 * kMinimumCapacity - 1".as_ptr(),
                c"v.size()".as_ptr(),
                &2usize.wrapping_mul(kMinimumCapacity).wrapping_sub(1),
                &DetachableVectorBase::size(&raw const v.base),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        122,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"2 * kMinimumCapacity - 1".as_ptr(),
                c"v.capacity()".as_ptr(),
                &2usize.wrapping_mul(kMinimumCapacity).wrapping_sub(1),
                &DetachableVectorBase::capacity(&raw const v.base),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
    }
}

pub static DetachableVector_ShrinkToFit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DetachableVector_ShrinkToFit_Test_test_info_() {
    *DetachableVector_ShrinkToFit_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5f22);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DetachableVector".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ShrinkToFit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/detachable-vector-unittest.cc".as_ptr(),
                92,
            ),
            unique_ptr_5f22::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DetachableVector_ShrinkToFit_Test>>(TestFactoryImpl::<
                    DetachableVector_ShrinkToFit_Test,
                >::internal_new_5d303(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DetachableVector_ShrinkToFit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
